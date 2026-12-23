use serde::{Deserialize, Deserializer, Serialize, de};

use crate::{DEFAULT_DEEPINFRA_MODEL, QueueConfig};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OcrProvider {
    DeepInfra,
    OpenRouter,
}

impl OcrProvider {
    pub const fn is_supported(self) -> bool {
        matches!(self, Self::DeepInfra)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OcrSettings {
    provider: OcrProvider,
    model: String,
    concurrency: usize,
    requests_per_minute: usize,
}

impl OcrSettings {
    pub fn new(
        provider: OcrProvider,
        model: impl Into<String>,
        concurrency: usize,
        requests_per_minute: usize,
    ) -> Result<Self, &'static str> {
        let model = model.into();
        if !provider.is_supported() {
            return Err("unsupported provider");
        }
        if model.trim().is_empty() {
            return Err("model must not be blank");
        }
        QueueConfig::new(concurrency, requests_per_minute)
            .map_err(|_| "queue limits must be positive")?;
        Ok(Self {
            provider,
            model,
            concurrency,
            requests_per_minute,
        })
    }

    pub fn provider(&self) -> OcrProvider {
        self.provider
    }
    pub fn model(&self) -> &str {
        &self.model
    }
    pub fn queue_config(&self) -> QueueConfig {
        QueueConfig::new(self.concurrency, self.requests_per_minute)
            .expect("settings limits are validated")
    }
}

impl Default for OcrSettings {
    fn default() -> Self {
        Self::new(OcrProvider::DeepInfra, DEFAULT_DEEPINFRA_MODEL, 2, 10)
            .expect("defaults are valid")
    }
}

impl<'de> Deserialize<'de> for OcrSettings {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            provider: OcrProvider,
            model: String,
            concurrency: usize,
            requests_per_minute: usize,
        }
        let fields = Fields::deserialize(deserializer)?;
        Self::new(
            fields.provider,
            fields.model,
            fields.concurrency,
            fields.requests_per_minute,
        )
        .map_err(de::Error::custom)
    }
}
