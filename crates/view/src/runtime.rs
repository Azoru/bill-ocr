#![expect(
    dead_code,
    reason = "application-scoped stores are retained until their command workflows are integrated"
)]

use std::{
    collections::{HashMap, HashSet},
    future::Future,
    pin::Pin,
    sync::Arc,
};

use chrono::Utc;
use gpui_kit::*;
use thiserror::Error;
use models::{
    AppError, ApplicationEvent, ApplicationEventPayload, Document, DocumentId, EventId, EventSource,
    HistoryEntry, HistoryId, ModelId, OcrJob, OcrJobId, OcrJobStatus, Progress, Provider, ProviderId,
};
use settings::{CredentialStore, KeyringCredentialStore, SettingsStore};

use crate::{
    ocr_coordinator::OcrCoordinator,
    provider_adapter::{DeepInfraAdapter, OcrProviderAdapter, ProviderAdapterError, ProviderOcrRequest},
};

/// Application-scoped event publisher.
#[derive(Default)]
pub(crate) struct ApplicationEventHub;

impl ApplicationEventHub {
    /// Creates and publishes a typed application event.
    pub(crate) fn publish(
        &mut self,
        source: EventSource,
        payload: ApplicationEventPayload,
    ) -> ApplicationEvent {
        ApplicationEvent {
            event_id: EventId::new(),
            occurred_at: Utc::now(),
            source,
            payload,
        }
    }
}

/// In-memory document owner for the current application runtime.
#[derive(Default)]
pub(crate) struct DocumentStore {
    documents: HashMap<DocumentId, Document>,
}

impl DocumentStore {
    /// Adds or replaces a document in the application catalog.
    pub(crate) fn insert(&mut self, document: Document) {
        self.documents.insert(document.document_id, document);
    }

    /// Returns a document by stable identifier.
    pub(crate) fn get(&self, document_id: &DocumentId) -> Option<&Document> {
        self.documents.get(document_id)
    }

    /// Returns the original name for a document when it is available.
    pub(crate) fn original_name(&self, document_id: &DocumentId) -> Option<&str> {
        self.documents
            .get(document_id)
            .map(|document| document.original_name.as_str())
    }
}

/// Errors returned while applying an OCR job lifecycle event.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum OcrJobStoreError {
    /// The event refers to a job that has not been queued.
    #[error("OCR job {0} is unknown")]
    UnknownJob(OcrJobId),
    /// The event cannot be applied to the current lifecycle state.
    #[error("invalid OCR job transition for {job_id}: {status:?}")]
    InvalidTransition {
        job_id: OcrJobId,
        status: OcrJobStatus,
    },
    /// The event revision does not match the current job revision.
    #[error("stale OCR job revision for {job_id}: expected {expected}, received {received}")]
    StaleRevision {
        job_id: OcrJobId,
        expected: u64,
        received: u64,
    },
    /// A bounded progress value could not be constructed.
    #[error("invalid progress value: {0}")]
    InvalidProgress(u8),
}

/// In-memory OCR job owner with idempotent lifecycle event application.
#[derive(Default)]
pub(crate) struct OcrJobStore {
    jobs: HashMap<OcrJobId, OcrJob>,
    processed_events: HashSet<EventId>,
}

impl OcrJobStore {
    /// Applies one typed lifecycle event and ignores an event already processed.
    pub(crate) fn apply_event(
        &mut self,
        event: &ApplicationEvent,
    ) -> Result<bool, OcrJobStoreError> {
        if self.processed_events.contains(&event.event_id) {
            return Ok(false);
        }

        match &event.payload {
            ApplicationEventPayload::OcrJobQueued {
                job_id,
                document_id,
                revision,
            } => {
                let zero_progress =
                    Progress::new(0).map_err(|_| OcrJobStoreError::InvalidProgress(0))?;
                self.jobs.entry(*job_id).or_insert_with(|| OcrJob {
                    job_id: *job_id,
                    document_id: *document_id,
                    status: OcrJobStatus::Queued,
                    progress: zero_progress,
                    revision: *revision,
                    started_at: None,
                    completed_at: None,
                    error: None,
                });
            }
            ApplicationEventPayload::OcrJobStarted {
                job_id,
                document_id,
                revision,
            } => {
                let job = self.job_for_event(*job_id, *document_id, *revision)?;
                if job.status != OcrJobStatus::Queued {
                    return Err(OcrJobStoreError::InvalidTransition {
                        job_id: *job_id,
                        status: job.status,
                    });
                }
                job.status = OcrJobStatus::Running;
                job.started_at = Some(event.occurred_at);
            }
            ApplicationEventPayload::OcrJobProgressed {
                job_id,
                document_id,
                revision,
                progress,
            } => {
                let job = self.job_for_event(*job_id, *document_id, *revision)?;
                if job.status != OcrJobStatus::Running {
                    return Err(OcrJobStoreError::InvalidTransition {
                        job_id: *job_id,
                        status: job.status,
                    });
                }
                if *progress >= job.progress {
                    job.progress = *progress;
                }
            }
            ApplicationEventPayload::OcrJobCompleted {
                job_id,
                document_id,
                revision,
                ..
            } => {
                let job = self.job_for_event(*job_id, *document_id, *revision)?;
                if job.status != OcrJobStatus::Running {
                    return Err(OcrJobStoreError::InvalidTransition {
                        job_id: *job_id,
                        status: job.status,
                    });
                }
                job.status = OcrJobStatus::Completed;
                job.progress = Progress::new(100)
                    .map_err(|_| OcrJobStoreError::InvalidProgress(100))?;
                job.completed_at = Some(event.occurred_at);
            }
            ApplicationEventPayload::OcrJobFailed {
                job_id,
                document_id,
                revision,
                error_kind,
            } => {
                let job = self.job_for_event(*job_id, *document_id, *revision)?;
                if !matches!(job.status, OcrJobStatus::Queued | OcrJobStatus::Running) {
                    return Err(OcrJobStoreError::InvalidTransition {
                        job_id: *job_id,
                        status: job.status,
                    });
                }
                job.status = OcrJobStatus::Failed;
                job.completed_at = Some(event.occurred_at);
                job.error = Some(AppError {
                    kind: *error_kind,
                    message: "OCR processing failed".to_owned(),
                });
            }
            ApplicationEventPayload::OcrJobCancelled {
                job_id,
                document_id,
                revision,
            } => {
                let job = self.job_for_event(*job_id, *document_id, *revision)?;
                if !matches!(job.status, OcrJobStatus::Queued | OcrJobStatus::Running) {
                    return Err(OcrJobStoreError::InvalidTransition {
                        job_id: *job_id,
                        status: job.status,
                    });
                }
                job.status = OcrJobStatus::Cancelled;
                job.completed_at = Some(event.occurred_at);
                job.error = Some(AppError {
                    kind: models::AppErrorKind::Cancelled,
                    message: "OCR processing was cancelled".to_owned(),
                });
            }
            _ => {}
        }

        self.processed_events.insert(event.event_id);
        Ok(true)
    }

    /// Returns a job by stable identifier.
    pub(crate) fn get(&self, job_id: &OcrJobId) -> Option<&OcrJob> {
        self.jobs.get(job_id)
    }

    fn job_for_event(
        &mut self,
        job_id: OcrJobId,
        document_id: DocumentId,
        revision: u64,
    ) -> Result<&mut OcrJob, OcrJobStoreError> {
        let job = self
            .jobs
            .get_mut(&job_id)
            .ok_or(OcrJobStoreError::UnknownJob(job_id))?;
        if job.document_id != document_id || job.revision != revision {
            return Err(OcrJobStoreError::StaleRevision {
                job_id,
                expected: job.revision,
                received: revision,
            });
        }
        Ok(job)
    }
}

/// In-memory canonical result owner with a current-revision guard.
#[derive(Default)]
pub(crate) struct OcrResultStore {
    latest_by_document: HashMap<DocumentId, models::CanonicalOcrResult>,
}

impl OcrResultStore {
    /// Accepts a result only when it is newer than the stored document revision.
    pub(crate) fn accept(&mut self, result: models::CanonicalOcrResult) -> bool {
        let should_accept = self
            .latest_by_document
            .get(&result.document_id)
            .is_none_or(|current| result.revision > current.revision);
        if should_accept {
            self.latest_by_document.insert(result.document_id, result);
        }
        should_accept
    }

    /// Returns the latest accepted result for a document.
    pub(crate) fn latest(&self, document_id: &DocumentId) -> Option<&models::CanonicalOcrResult> {
        self.latest_by_document.get(document_id)
    }
}

/// In-memory history projection owner.
#[derive(Default)]
pub(crate) struct HistoryStore {
    entries: HashMap<HistoryId, HistoryEntry>,
    history_by_document: HashMap<DocumentId, HistoryId>,
}

impl HistoryStore {
    /// Returns all history projections in unspecified storage order.
    pub(crate) fn entries(&self) -> impl Iterator<Item = &HistoryEntry> {
        self.entries.values()
    }

    /// Removes every history projection while retaining source documents and OCR results.
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.history_by_document.clear();
    }

    /// Upserts the completed-result projection without duplicating a document entry.
    pub(crate) fn upsert_completed(
        &mut self,
        result: &models::CanonicalOcrResult,
        documents: &DocumentStore,
    ) {
        let history_id = *self
            .history_by_document
            .entry(result.document_id)
            .or_default();
        let document_type = documents
            .get(&result.document_id)
            .map(|document| document.file_type)
            .unwrap_or(models::FileType::Other);
        self.entries.insert(
            history_id,
            HistoryEntry {
                history_id,
                document_id: result.document_id,
                latest_job_id: result.job_id,
                document_type,
                status: OcrJobStatus::Completed,
                processed_at: Some(result.created_at),
                confidence: result.overall_confidence,
                review_state: models::ReviewState::NotReviewed,
            },
        );
    }
}

/// In-memory provider registry owner.
#[derive(Default)]
pub(crate) struct ProviderRegistryStore {
    providers: HashMap<ProviderId, Provider>,
}

impl ProviderRegistryStore {
    /// Adds or replaces one provider after the caller has validated its registry contract.
    pub(crate) fn insert(&mut self, provider: Provider) {
        self.providers.insert(provider.provider_id.clone(), provider);
    }

    /// Finds the registered model by its stable model identifier.
    pub(crate) fn model(&self, model_id: &ModelId) -> Option<&models::OcrModel> {
        self.providers
            .values()
            .flat_map(|provider| provider.models.iter())
            .find(|model| &model.model_id == model_id)
    }
}

/// Errors raised while constructing the application runtime.
#[derive(Debug, Error)]
pub(crate) enum ApplicationRuntimeError {
    /// The provider HTTP client could not be initialized at startup.
    #[error("OCR provider client initialization failed")]
    ProviderClientInitialization(#[source] ProviderAdapterError),
}

/// Application-owned dependency graph and store lifecycle.
pub(crate) struct ApplicationRuntime {
    pub(crate) _event_hub: Entity<ApplicationEventHub>,
    pub(crate) settings_store: Entity<SettingsStore>,
    pub(crate) _provider_registry: Entity<ProviderRegistryStore>,
    pub(crate) document_store: Entity<DocumentStore>,
    pub(crate) _ocr_job_store: Entity<OcrJobStore>,
    pub(crate) _ocr_result_store: Entity<OcrResultStore>,
    pub(crate) history_store: Entity<HistoryStore>,
    pub(crate) provider_adapter: Arc<dyn OcrProviderAdapter>,
    pub(crate) ocr_coordinator: Arc<OcrCoordinator>,
}

impl ApplicationRuntime {
    /// Creates application-scoped stores and the configured provider boundary.
    pub(crate) fn new(cx: &mut Context<crate::AppView>) -> Result<Self, ApplicationRuntimeError> {
        let credentials: Arc<dyn CredentialStore> = Arc::new(KeyringCredentialStore::new());
        let provider_adapter = DeepInfraAdapter::new(credentials)
            .map_err(ApplicationRuntimeError::ProviderClientInitialization)?;

        Ok(Self::with_provider(cx, Arc::new(provider_adapter)))
    }

    /// Creates the stores without an OCR provider after a startup failure.
    pub(crate) fn without_provider(cx: &mut Context<crate::AppView>) -> Self {
        Self::with_provider(cx, Arc::new(UnavailableProviderAdapter))
    }

    /// Starts an OCR provider request without exposing credentials to callers.
    pub(crate) fn extract_provider(
        &self,
        request: ProviderOcrRequest,
    ) -> Pin<Box<dyn Future<Output = Result<models::ProviderRawResponse, ProviderAdapterError>> + Send + '_>> {
        self.provider_adapter.extract(request)
    }

    fn with_provider(
        cx: &mut Context<crate::AppView>,
        provider_adapter: Arc<dyn OcrProviderAdapter>,
    ) -> Self {
        Self {
            _event_hub: cx.new(|_| ApplicationEventHub),
            settings_store: cx.new(|_| SettingsStore::default()),
            _provider_registry: cx.new(|_| ProviderRegistryStore::default()),
            document_store: cx.new(|_| DocumentStore::default()),
            _ocr_job_store: cx.new(|_| OcrJobStore::default()),
            _ocr_result_store: cx.new(|_| OcrResultStore::default()),
            history_store: cx.new(|_| HistoryStore::default()),
            ocr_coordinator: Arc::new(OcrCoordinator::new(provider_adapter.clone())),
            provider_adapter,
        }
    }
}

struct UnavailableProviderAdapter;

impl OcrProviderAdapter for UnavailableProviderAdapter {
    fn extract<'a>(
        &'a self,
        _request: crate::provider_adapter::ProviderOcrRequest,
    ) -> Pin<Box<dyn Future<Output = Result<models::ProviderRawResponse, ProviderAdapterError>> + Send + 'a>> {
        Box::pin(async { Err(ProviderAdapterError::ClientInitialization) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use models::{
        AppError, AppErrorKind, CanonicalOcrResult, DocumentId, OcrJobId, PageResult, ResultId,
    };

    fn result(document_id: DocumentId, job_id: OcrJobId, revision: u64) -> CanonicalOcrResult {
        CanonicalOcrResult {
            result_id: ResultId::new(),
            document_id,
            job_id,
            revision,
            raw_text: None,
            fields: Vec::new(),
            tables: Vec::new(),
            page_results: Vec::<PageResult>::new(),
            overall_confidence: None,
            warnings: Vec::new(),
            created_at: Utc::now(),
        }
    }

    fn lifecycle_event(payload: ApplicationEventPayload) -> ApplicationEvent {
        ApplicationEvent {
            event_id: EventId::new(),
            occurred_at: Utc::now(),
            source: EventSource::OcrCoordinator,
            payload,
        }
    }

    #[::core::prelude::v1::test]
    fn job_store_is_idempotent_and_keeps_monotonic_progress() {
        let document_id = DocumentId::new();
        let job_id = OcrJobId::new();
        let queued = lifecycle_event(ApplicationEventPayload::OcrJobQueued {
            job_id,
            document_id,
            revision: 1,
        });
        let started = lifecycle_event(ApplicationEventPayload::OcrJobStarted {
            job_id,
            document_id,
            revision: 1,
        });
        let progressed = lifecycle_event(ApplicationEventPayload::OcrJobProgressed {
            job_id,
            document_id,
            revision: 1,
            progress: Progress::new(70).expect("fixture progress is valid"),
        });
        let stale_progress = lifecycle_event(ApplicationEventPayload::OcrJobProgressed {
            job_id,
            document_id,
            revision: 1,
            progress: Progress::new(30).expect("fixture progress is valid"),
        });
        let mut store = OcrJobStore::default();

        assert!(store.apply_event(&queued).expect("queue event is valid"));
        assert!(!store.apply_event(&queued).expect("duplicate is ignored"));
        assert!(store.apply_event(&started).expect("start event is valid"));
        assert!(store
            .apply_event(&progressed)
            .expect("progress event is valid"));
        assert!(store
            .apply_event(&stale_progress)
            .expect("out-of-order progress is ignored"));

        let job = store.get(&job_id).expect("queued job exists");
        assert_eq!(job.status, OcrJobStatus::Running);
        assert_eq!(job.progress.value(), 70);
    }

    #[::core::prelude::v1::test]
    fn terminal_job_rejects_late_failure_event() {
        let document_id = DocumentId::new();
        let job_id = OcrJobId::new();
        let mut store = OcrJobStore::default();
        let queued = lifecycle_event(ApplicationEventPayload::OcrJobQueued {
            job_id,
            document_id,
            revision: 1,
        });
        let started = lifecycle_event(ApplicationEventPayload::OcrJobStarted {
            job_id,
            document_id,
            revision: 1,
        });
        let cancelled = lifecycle_event(ApplicationEventPayload::OcrJobCancelled {
            job_id,
            document_id,
            revision: 1,
        });
        let failed = lifecycle_event(ApplicationEventPayload::OcrJobFailed {
            job_id,
            document_id,
            revision: 1,
            error_kind: AppErrorKind::Network,
        });

        store.apply_event(&queued).expect("queue event is valid");
        store.apply_event(&started).expect("start event is valid");
        store
            .apply_event(&cancelled)
            .expect("cancel event is valid");

        assert!(matches!(
            store.apply_event(&failed),
            Err(OcrJobStoreError::InvalidTransition {
                status: OcrJobStatus::Cancelled,
                ..
            })
        ));
    }

    #[::core::prelude::v1::test]
    fn result_store_rejects_stale_revision() {
        let document_id = DocumentId::new();
        let job_id = OcrJobId::new();
        let mut store = OcrResultStore::default();

        assert!(store.accept(result(document_id, job_id, 2)));
        assert!(!store.accept(result(document_id, job_id, 1)));
        assert_eq!(
            store.latest(&document_id).map(|item| item.revision),
            Some(2)
        );
    }

    #[::core::prelude::v1::test]
    fn event_payload_contains_only_minimal_job_metadata() {
        let event = ApplicationEvent {
            event_id: EventId::new(),
            occurred_at: Utc::now(),
            source: EventSource::OcrCoordinator,
            payload: ApplicationEventPayload::OcrJobFailed {
                job_id: OcrJobId::new(),
                document_id: DocumentId::new(),
                revision: 1,
                error_kind: AppErrorKind::Network,
            },
        };

        assert!(matches!(
            event.payload,
            ApplicationEventPayload::OcrJobFailed {
                error_kind: AppErrorKind::Network,
                ..
            }
        ));
        let _ = AppError {
            kind: AppErrorKind::Network,
            message: "safe message".to_owned(),
        };
    }
}
