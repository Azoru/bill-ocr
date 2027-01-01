#![expect(
    dead_code,
    reason = "OCR command and consumer APIs are retained until Workspace command wiring is implemented"
)]

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use chrono::Utc;
use models::{
    AppErrorKind, ApplicationEvent, ApplicationEventPayload, CanonicalOcrResult, Document,
    DocumentId, EventId, EventSource, ModelId, OcrJobId, ProviderId, ResultId,
    validate_result_geometry, normalize_provider_response,
};
use thiserror::Error;

use crate::provider_adapter::{OcrProviderAdapter, ProviderAdapterError, ProviderOcrRequest};
use crate::runtime::{DocumentStore, OcrResultStore, ProviderRegistryStore};

/// Input for one OCR execution. It contains no credential or raw document content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RunOcrRequest {
    pub(crate) document_id: DocumentId,
    pub(crate) provider_id: ProviderId,
    pub(crate) model_id: ModelId,
    pub(crate) image_url: String,
    pub(crate) prompt: String,
    pub(crate) max_tokens: u32,
}

/// An OCR execution result together with lifecycle events produced before result acceptance.
#[derive(Debug)]
pub(crate) struct OcrExecutionOutcome {
    pub(crate) job_id: OcrJobId,
    pub(crate) document_id: DocumentId,
    pub(crate) revision: u64,
    pub(crate) events: Vec<ApplicationEvent>,
    pub(crate) result: Result<CanonicalOcrResult, OcrCoordinatorError>,
}

/// Errors raised while validating or executing an OCR command.
#[derive(Debug, Error)]
pub(crate) enum OcrCoordinatorError {
    /// The command referenced a document absent from the document store.
    #[error("document is not available for OCR")]
    MissingDocument,
    /// The command referenced a model absent from the provider registry.
    #[error("OCR model is not registered")]
    UnknownModel,
    /// The model belongs to a different provider.
    #[error("OCR model does not belong to the selected provider")]
    ModelProviderMismatch,
    /// Provider execution failed at the adapter boundary.
    #[error(transparent)]
    Provider(#[from] ProviderAdapterError),
    /// Provider output could not be normalized.
    #[error(transparent)]
    Normalization(#[from] models::NormalizationError),
    /// Canonical result geometry is inconsistent with the source document.
    #[error(transparent)]
    Geometry(#[from] models::DomainValidationError),
    /// The execution was cancelled before its result was accepted.
    #[error("OCR execution was cancelled")]
    Cancelled,
    /// Internal coordinator state could not be accessed.
    #[error("OCR coordinator state is unavailable")]
    StateUnavailable,
}

impl OcrCoordinatorError {
    fn app_error_kind(&self) -> AppErrorKind {
        match self {
            Self::MissingDocument | Self::UnknownModel | Self::ModelProviderMismatch | Self::Geometry(_) => {
                AppErrorKind::Validation
            }
            Self::Provider(ProviderAdapterError::Credential(_)) => AppErrorKind::Authentication,
            Self::Provider(ProviderAdapterError::Parse) | Self::Normalization(_) => AppErrorKind::Parse,
            Self::Provider(_) => AppErrorKind::Network,
            Self::Cancelled => AppErrorKind::Cancelled,
            Self::StateUnavailable => AppErrorKind::Unknown,
        }
    }
}

/// Coordinates provider execution and revision/cancellation checks independently of views.
pub(crate) struct OcrCoordinator {
    adapter: Arc<dyn OcrProviderAdapter>,
    revisions: Mutex<HashMap<DocumentId, u64>>,
    cancelled_jobs: Mutex<std::collections::HashSet<OcrJobId>>,
}

impl OcrCoordinator {
    pub(crate) fn new(adapter: Arc<dyn OcrProviderAdapter>) -> Self {
        Self {
            adapter,
            revisions: Mutex::new(HashMap::new()),
            cancelled_jobs: Mutex::new(std::collections::HashSet::new()),
        }
    }

    /// Marks a queued or running job as cancelled. The worker observes this before accepting output.
    pub(crate) fn cancel(&self, job_id: OcrJobId) -> Result<(), OcrCoordinatorError> {
        self.cancelled_jobs
            .lock()
            .map_err(|_| OcrCoordinatorError::StateUnavailable)?
            .insert(job_id);
        Ok(())
    }

    /// Executes OCR and returns events up to the result-acceptance boundary.
    pub(crate) async fn execute(
        &self,
        request: RunOcrRequest,
        document: Option<&Document>,
        registry: &ProviderRegistryStore,
    ) -> OcrExecutionOutcome {
        let job_id = OcrJobId::new();
        let revision = match self.next_revision(request.document_id) {
            Ok(revision) => revision,
            Err(error) => {
                return OcrExecutionOutcome {
                    job_id,
                    document_id: request.document_id,
                    revision: 0,
                    events: Vec::new(),
                    result: Err(error),
                };
            }
        };
        let mut events = vec![event(ApplicationEventPayload::OcrJobQueued {
            job_id,
            document_id: request.document_id,
            revision,
        })];

        let failure = |error: OcrCoordinatorError, events: &mut Vec<ApplicationEvent>| {
            events.push(event(ApplicationEventPayload::OcrJobFailed {
                job_id,
                document_id: request.document_id,
                revision,
                error_kind: error.app_error_kind(),
            }));
            error
        };

        let Some(document) = document else {
            return OcrExecutionOutcome {
                job_id,
                document_id: request.document_id,
                revision,
                result: Err(failure(OcrCoordinatorError::MissingDocument, &mut events)),
                events,
            };
        };
        let Some(model) = registry.model(&request.model_id) else {
            return OcrExecutionOutcome {
                job_id,
                document_id: request.document_id,
                revision,
                result: Err(failure(OcrCoordinatorError::UnknownModel, &mut events)),
                events,
            };
        };
        if model.provider_id != request.provider_id {
            return OcrExecutionOutcome {
                job_id,
                document_id: request.document_id,
                revision,
                result: Err(failure(OcrCoordinatorError::ModelProviderMismatch, &mut events)),
                events,
            };
        }

        events.push(event(ApplicationEventPayload::OcrJobStarted {
            job_id,
            document_id: request.document_id,
            revision,
        }));
        let provider_request = ProviderOcrRequest {
            provider_id: request.provider_id.as_str().to_owned(),
            model_id: request.model_id,
            image_url: request.image_url,
            prompt: request.prompt,
            max_tokens: request.max_tokens,
        };
        let raw_response = match self.adapter.extract(provider_request).await {
            Ok(response) => response,
            Err(error) => {
                let error = OcrCoordinatorError::Provider(error);
                return OcrExecutionOutcome {
                    job_id,
                    document_id: request.document_id,
                    revision,
                    result: Err(failure(error, &mut events)),
                    events,
                };
            }
        };

        if self.is_cancelled(job_id) {
            events.push(event(ApplicationEventPayload::OcrJobCancelled {
                job_id,
                document_id: request.document_id,
                revision,
            }));
            return OcrExecutionOutcome {
                job_id,
                document_id: request.document_id,
                revision,
                result: Err(OcrCoordinatorError::Cancelled),
                events,
            };
        }

        let progress = match models::Progress::new(90) {
            Ok(progress) => progress,
            Err(_) => {
                let error = OcrCoordinatorError::StateUnavailable;
                return OcrExecutionOutcome {
                    job_id,
                    document_id: request.document_id,
                    revision,
                    result: Err(failure(error, &mut events)),
                    events,
                };
            }
        };
        events.push(event(ApplicationEventPayload::OcrJobProgressed {
            job_id,
            document_id: request.document_id,
            revision,
            progress,
        }));
        let result = normalize_provider_response(&raw_response, request.document_id, job_id, revision)
            .map_err(OcrCoordinatorError::Normalization)
            .and_then(|result| {
                validate_result_geometry(&result, document)
                    .map(|_| result)
                    .map_err(OcrCoordinatorError::Geometry)
            });
        match result {
            Ok(result) => OcrExecutionOutcome {
                job_id,
                document_id: request.document_id,
                revision,
                events,
                result: Ok(result),
            },
            Err(error) => OcrExecutionOutcome {
                job_id,
                document_id: request.document_id,
                revision,
                result: Err(failure(error, &mut events)),
                events,
            },
        }
    }

    /// Creates completion only after the result store has accepted the result.
    pub(crate) fn completion_event(
        &self,
        job_id: OcrJobId,
        document_id: DocumentId,
        revision: u64,
        result_id: ResultId,
    ) -> ApplicationEvent {
        event(ApplicationEventPayload::OcrJobCompleted {
            job_id,
            document_id,
            revision,
            result_id,
        })
    }

    fn next_revision(&self, document_id: DocumentId) -> Result<u64, OcrCoordinatorError> {
        let mut revisions = self
            .revisions
            .lock()
            .map_err(|_| OcrCoordinatorError::StateUnavailable)?;
        let revision = revisions.entry(document_id).or_insert(0);
        *revision = revision.saturating_add(1);
        Ok(*revision)
    }

    fn is_cancelled(&self, job_id: OcrJobId) -> bool {
        self.cancelled_jobs
            .lock()
            .map(|jobs| jobs.contains(&job_id))
            .unwrap_or(true)
    }
}

pub(crate) fn apply_execution(
    outcome: OcrExecutionOutcome,
    job_store: &mut crate::runtime::OcrJobStore,
    result_store: &mut OcrResultStore,
    history_store: &mut crate::runtime::HistoryStore,
    document_store: &DocumentStore,
    coordinator: &OcrCoordinator,
) -> Result<bool, OcrCoordinatorError> {
    for event in &outcome.events {
        job_store
            .apply_event(event)
            .map_err(|_| OcrCoordinatorError::StateUnavailable)?;
    }

    let Ok(result) = outcome.result else {
        return Ok(false);
    };
    if !result_store.accept(result.clone()) {
        return Ok(false);
    }
    let completed = coordinator.completion_event(
        outcome.job_id,
        outcome.document_id,
        outcome.revision,
        result.result_id,
    );
    job_store
        .apply_event(&completed)
        .map_err(|_| OcrCoordinatorError::StateUnavailable)?;
    history_store.upsert_completed(&result, document_store);
    Ok(true)
}

fn event(payload: ApplicationEventPayload) -> ApplicationEvent {
    ApplicationEvent {
        event_id: EventId::new(),
        occurred_at: Utc::now(),
        source: EventSource::OcrCoordinator,
        payload,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider_adapter::OcrProviderAdapter;
    use models::{
        DocumentPage, DocumentSource, FileType, OcrCapabilities, OcrModel, PageId, PageSize,
        PreprocessingState, Provider, TableCellValue,
    };
    use std::future::Future;
    use std::pin::Pin;

    struct FakeAdapter {
        response: models::ProviderRawResponse,
    }

    impl OcrProviderAdapter for FakeAdapter {
        fn extract<'a>(
            &'a self,
            _request: ProviderOcrRequest,
        ) -> Pin<Box<dyn Future<Output = Result<models::ProviderRawResponse, ProviderAdapterError>> + Send + 'a>> {
            let response = self.response.clone();
            Box::pin(async move { Ok(response) })
        }
    }

    fn document() -> Document {
        let id = DocumentId::new();
        Document {
            document_id: id,
            source: DocumentSource::Reference { value: "fixture".to_owned(), available: true },
            original_name: "fixture.png".to_owned(),
            file_type: FileType::Png,
            file_size: 1,
            page_count: 1,
            created_at: Utc::now(),
            pages: vec![DocumentPage {
                page_id: PageId::new(),
                document_id: id,
                page_number: 1,
                source_size: PageSize::new(100, 100).expect("fixture size is valid"),
                orientation: models::Orientation::None,
                preview_reference: None,
                preprocessing_state: PreprocessingState::Completed,
            }],
        }
    }

    fn registry(provider_id: &ProviderId, model_id: &ModelId) -> ProviderRegistryStore {
        let mut registry = ProviderRegistryStore::default();
        registry.insert(Provider {
            provider_id: provider_id.clone(),
            name: "Fixture".to_owned(),
            base_url: "https://fixture.test".to_owned(),
            models: vec![OcrModel {
                model_id: model_id.clone(),
                provider_id: provider_id.clone(),
                name: "Fixture model".to_owned(),
                version: "1".to_owned(),
                capabilities: OcrCapabilities {
                    vision_input: true,
                    structured_output: true,
                    bounding_box: false,
                    confidence: false,
                    context_limit: None,
                },
            }],
        });
        registry
    }

    fn response() -> models::ProviderRawResponse {
        models::ProviderRawResponse {
            provider_request_id: None,
            content: Some(r#"{"raw_text":"fixture","fields":[],"tables":[]}"#.to_owned()),
            structured_output: None,
            usage: None,
            provider_metadata: None,
        }
    }

    #[::core::prelude::v1::test]
    fn successful_execution_emits_no_completion_before_acceptance() {
        let document = document();
        let provider_id = ProviderId::new("fixture").expect("fixture provider id");
        let model_id = ModelId::new("fixture-model").expect("fixture model id");
        let coordinator = OcrCoordinator::new(Arc::new(FakeAdapter { response: response() }));
        let request = RunOcrRequest {
            document_id: document.document_id,
            provider_id: provider_id.clone(),
            model_id: model_id.clone(),
            image_url: "https://fixture.test/image.png".to_owned(),
            prompt: "Extract JSON".to_owned(),
            max_tokens: 128,
        };

        let outcome = gpui_kit::block_on(coordinator.execute(
            request,
            Some(&document),
            &registry(&provider_id, &model_id),
        ));

        assert!(outcome.result.is_ok());
        assert!(!outcome.events.iter().any(|event| matches!(
            event.payload,
            ApplicationEventPayload::OcrJobCompleted { .. }
        )));
    }

    #[::core::prelude::v1::test]
    fn stale_result_is_rejected_by_projection_application() {
        let document = document();
        let provider_id = ProviderId::new("fixture").expect("fixture provider id");
        let model_id = ModelId::new("fixture-model").expect("fixture model id");
        let coordinator = OcrCoordinator::new(Arc::new(FakeAdapter { response: response() }));
        let request = RunOcrRequest {
            document_id: document.document_id,
            provider_id: provider_id.clone(),
            model_id: model_id.clone(),
            image_url: "https://fixture.test/image.png".to_owned(),
            prompt: "Extract JSON".to_owned(),
            max_tokens: 128,
        };
        let first = gpui_kit::block_on(coordinator.execute(
            request.clone(), Some(&document), &registry(&provider_id, &model_id),
        ));
        let second = gpui_kit::block_on(coordinator.execute(
            request, Some(&document), &registry(&provider_id, &model_id),
        ));
        let first_result = first.result.expect("first result succeeds");
        let second_result = second.result.expect("second result succeeds");
        let mut result_store = OcrResultStore::default();
        assert!(result_store.accept(second_result));
        assert!(!result_store.accept(first_result));
        assert_eq!(result_store.latest(&document.document_id).map(|result| result.revision), Some(2));
        assert_eq!(TableCellValue::Integer(1), TableCellValue::Integer(1));
    }
}
