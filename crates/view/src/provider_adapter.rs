use std::{future::Future, pin::Pin, sync::Arc};

use models::{ModelId, ProviderRawResponse};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use settings::CredentialStore;
use thiserror::Error;

const DEEPINFRA_PROVIDER_ID: &str = "deepinfra";
const DEEPINFRA_BASE_URL: &str = "https://api.deepinfra.com/v1/anthropic";

/// A provider request containing only non-secret OCR input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProviderOcrRequest {
    pub(crate) provider_id: String,
    pub(crate) model_id: ModelId,
    pub(crate) image_url: String,
    pub(crate) prompt: String,
    pub(crate) max_tokens: u32,
}

/// Errors returned by a provider adapter without exposing credentials or raw responses.
#[derive(Debug, Error)]
pub(crate) enum ProviderAdapterError {
    /// The configured provider is not supported by this adapter.
    #[error("unsupported OCR provider")]
    UnsupportedProvider,
    /// The request could not be constructed from the supplied input.
    #[error("invalid OCR provider request: {0}")]
    InvalidRequest(&'static str),
    /// Credential lookup failed or no credential exists.
    #[error("OCR provider credential is unavailable")]
    Credential(#[from] settings::CredentialError),
    /// The HTTP client could not be initialized during application startup.
    #[error("OCR provider HTTP client initialization failed")]
    ClientInitialization,
    /// The network request failed before a response was received.
    #[error("OCR provider network request failed")]
    Network,
    /// The provider returned a non-success status.
    #[error("OCR provider returned an unsuccessful response")]
    HttpStatus,
    /// The provider response did not match the expected contract.
    #[error("OCR provider response could not be parsed")]
    Parse,
}

/// Boundary implemented by OCR provider clients.
pub(crate) trait OcrProviderAdapter: Send + Sync {
    fn extract<'a>(
        &'a self,
        request: ProviderOcrRequest,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderRawResponse, ProviderAdapterError>> + Send + 'a>>;
}

/// DeepInfra client using its OpenAI-compatible chat-completions contract.
pub(crate) struct DeepInfraAdapter {
    client: Client,
    credentials: Arc<dyn CredentialStore>,
    base_url: String,
}

impl DeepInfraAdapter {
    /// Creates a DeepInfra adapter with the production endpoint.
    pub(crate) fn new(credentials: Arc<dyn CredentialStore>) -> Result<Self, ProviderAdapterError> {
        let client = Client::builder()
            .build()
            .map_err(|_| ProviderAdapterError::ClientInitialization)?;
        Ok(Self {
            client,
            credentials,
            base_url: DEEPINFRA_BASE_URL.to_owned(),
        })
    }

    fn build_body(request: &ProviderOcrRequest) -> Result<ChatCompletionRequest, ProviderAdapterError> {
        if request.provider_id != DEEPINFRA_PROVIDER_ID {
            return Err(ProviderAdapterError::UnsupportedProvider);
        }
        if request.image_url.trim().is_empty() {
            return Err(ProviderAdapterError::InvalidRequest("image URL cannot be empty"));
        }
        if request.prompt.trim().is_empty() {
            return Err(ProviderAdapterError::InvalidRequest("prompt cannot be empty"));
        }
        if request.max_tokens == 0 {
            return Err(ProviderAdapterError::InvalidRequest("max tokens must be positive"));
        }

        Ok(ChatCompletionRequest {
            model: request.model_id.as_str().to_owned(),
            max_tokens: request.max_tokens,
            messages: vec![ChatMessage {
                role: "user".to_owned(),
                content: vec![MessageContent::Text {
                    text: request.prompt.clone(),
                }, MessageContent::ImageUrl {
                    image_url: ImageUrl {
                        url: request.image_url.clone(),
                    },
                }],
            }],
        })
    }
}

impl OcrProviderAdapter for DeepInfraAdapter {
    fn extract<'a>(
        &'a self,
        request: ProviderOcrRequest,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderRawResponse, ProviderAdapterError>> + Send + 'a>> {
        Box::pin(async move {
            let api_key = self
                .credentials
                .get_api_key(&request.provider_id)?
                .ok_or(ProviderAdapterError::Credential(
                    settings::CredentialError::Backend,
                ))?;
            let body = Self::build_body(&request)?;
            let response = self
                .client
                .post(format!("{}/chat/completions", self.base_url.trim_end_matches('/')))
                .bearer_auth(api_key)
                .json(&body)
                .send()
                .await
                .map_err(|_| ProviderAdapterError::Network)?;

            if !response.status().is_success() {
                return Err(ProviderAdapterError::HttpStatus);
            }

            let response = response
                .json::<ChatCompletionResponse>()
                .await
                .map_err(|_| ProviderAdapterError::Parse)?;
            let content = response
                .choices
                .first()
                .and_then(|choice| choice.message.content.clone())
                .ok_or(ProviderAdapterError::Parse)?;
            let structured_output = serde_json::from_str::<Value>(&content).ok();

            Ok(ProviderRawResponse {
                provider_request_id: response.id,
                content: Some(content),
                structured_output,
                usage: response.usage.map(|usage| usage.value),
                provider_metadata: None,
            })
        })
    }
}

#[derive(Debug, Serialize)]
struct ChatCompletionRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<ChatMessage>,
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: Vec<MessageContent>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
enum MessageContent {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image_url")]
    ImageUrl { image_url: ImageUrl },
}

#[derive(Debug, Serialize)]
struct ImageUrl {
    url: String,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    id: Option<String>,
    choices: Vec<ChatChoice>,
    usage: Option<UsageEnvelope>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessageResponse,
}

#[derive(Debug, Deserialize)]
struct ChatMessageResponse {
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UsageEnvelope {
    #[serde(flatten)]
    value: Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEEPINFRA_DEFAULT_MODEL: &str = "Qwen/Qwen3-VL-30B-A3B-Instruct";
    const DEFAULT_MAX_TOKENS: u32 = 4092;
    use std::{collections::HashMap, sync::Mutex};

    #[derive(Default)]
    struct FakeCredentialStore {
        values: Mutex<HashMap<String, String>>,
    }

    impl CredentialStore for FakeCredentialStore {
        fn set_api_key(&self, provider_id: &str, api_key: &str) -> Result<(), settings::CredentialError> {
            self.values
                .lock()
                .map_err(|_| settings::CredentialError::Backend)?
                .insert(provider_id.to_owned(), api_key.to_owned());
            Ok(())
        }

        fn get_api_key(&self, provider_id: &str) -> Result<Option<String>, settings::CredentialError> {
            Ok(self
                .values
                .lock()
                .map_err(|_| settings::CredentialError::Backend)?
                .get(provider_id)
                .cloned())
        }

        fn delete_api_key(&self, provider_id: &str) -> Result<(), settings::CredentialError> {
            self.values
                .lock()
                .map_err(|_| settings::CredentialError::Backend)?
                .remove(provider_id);
            Ok(())
        }
    }

    #[test]
    fn request_body_matches_deepinfra_vision_contract() {
        let model_id = ModelId::new(DEEPINFRA_DEFAULT_MODEL).expect("valid fixture model");
        let request = ProviderOcrRequest {
            provider_id: DEEPINFRA_PROVIDER_ID.to_owned(),
            model_id,
            image_url: "https://example.test/invoice.png".to_owned(),
            prompt: "Extract invoice fields as JSON".to_owned(),
            max_tokens: DEFAULT_MAX_TOKENS,
        };
        let body = DeepInfraAdapter::build_body(&request).expect("fixture request is valid");
        let value = serde_json::to_value(body).expect("request serializes");

        assert_eq!(value["model"], DEEPINFRA_DEFAULT_MODEL);
        assert_eq!(value["max_tokens"], DEFAULT_MAX_TOKENS);
        assert_eq!(value["messages"][0]["role"], "user");
        assert_eq!(value["messages"][0]["content"][0]["type"], "text");
        assert_eq!(
            value["messages"][0]["content"][1]["image_url"]["url"],
            "https://example.test/invoice.png"
        );
    }

    #[test]
    fn request_body_rejects_unknown_provider() {
        let request = ProviderOcrRequest {
            provider_id: "other".to_owned(),
            model_id: ModelId::new(DEEPINFRA_DEFAULT_MODEL).expect("valid fixture model"),
            image_url: "https://example.test/invoice.png".to_owned(),
            prompt: "Extract".to_owned(),
            max_tokens: DEFAULT_MAX_TOKENS,
        };

        assert!(matches!(
            DeepInfraAdapter::build_body(&request),
            Err(ProviderAdapterError::UnsupportedProvider)
        ));
    }

    #[test]
    fn adapter_keeps_credential_out_of_request_body() {
        let request = ProviderOcrRequest {
            provider_id: DEEPINFRA_PROVIDER_ID.to_owned(),
            model_id: ModelId::new(DEEPINFRA_DEFAULT_MODEL).expect("valid fixture model"),
            image_url: "https://example.test/invoice.png".to_owned(),
            prompt: "Extract".to_owned(),
            max_tokens: DEFAULT_MAX_TOKENS,
        };
        let body = DeepInfraAdapter::build_body(&request).expect("fixture request is valid");
        let serialized = serde_json::to_string(&body).expect("request serializes");

        assert!(!serialized.contains("DEEPINFRA_API_KEY"));
        assert!(!serialized.contains("secret"));
    }

    #[test]
    fn fake_credentials_are_send_sync_compatible() {
        let store: Arc<dyn CredentialStore> = Arc::new(FakeCredentialStore::default());
        store
            .set_api_key(DEEPINFRA_PROVIDER_ID, "secret")
            .expect("fixture credential stores");
        assert_eq!(
            store
                .get_api_key(DEEPINFRA_PROVIDER_ID)
                .expect("fixture lookup succeeds"),
            Some("secret".to_owned())
        );
    }
}
