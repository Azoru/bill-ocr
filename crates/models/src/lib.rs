//! Domain models and interchange contracts for document OCR processing.

use std::{fmt, path::PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

mod normalizer;
mod schema;
mod validation;

pub use normalizer::{NormalizationError, normalize_provider_response};
pub use schema::{
    SCHEMA_VERSION, SchemaValidationError, canonical_ocr_result_schema,
    provider_raw_response_schema, validate, validate_canonical_ocr_result,
    validate_provider_raw_response, validate_vlm_extraction_response,
    vlm_extraction_response_schema,
};
pub use validation::{
    DomainValidationError, validate_provider_registry, validate_result_geometry,
};
use uuid::Uuid;

macro_rules! id_type {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub struct $name(Uuid);

        impl $name {
            /// Creates a new runtime identifier.
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            /// Creates an identifier from an existing UUID.
            pub const fn from_uuid(value: Uuid) -> Self {
                Self(value)
            }

            /// Returns the underlying UUID.
            pub const fn as_uuid(self) -> Uuid {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}

id_type!(
    /// Stable identifier of an imported document.
    DocumentId
);
id_type!(
    /// Stable identifier of a page inside a document.
    PageId
);
id_type!(
    /// Identifier of an OCR execution.
    OcrJobId
);
id_type!(
    /// Identifier of a canonical OCR result version.
    ResultId
);
id_type!(
    /// Identifier of a history projection entry.
    HistoryId
);

/// Identifier of a configured cloud provider.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProviderId(String);

impl ProviderId {
    /// Creates a provider identifier when it is not blank.
    pub fn new(value: impl Into<String>) -> Result<Self, ModelError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ModelError::EmptyIdentifier("provider"));
        }
        Ok(Self(value))
    }

    /// Returns the registry identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProviderId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Identifier of a model in the provider registry.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ModelId(String);

impl ModelId {
    /// Creates a model identifier when it is not blank.
    pub fn new(value: impl Into<String>) -> Result<Self, ModelError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ModelError::EmptyIdentifier("model"));
        }
        Ok(Self(value))
    }

    /// Returns the registry identifier.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModelId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Errors raised while constructing a domain value.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ModelError {
    /// A required identifier was blank.
    #[error("{0} identifier cannot be blank")]
    EmptyIdentifier(&'static str),
    /// A page number must be one-based.
    #[error("page number must be greater than zero")]
    InvalidPageNumber,
    /// A confidence must be finite and within the inclusive unit interval.
    #[error("confidence must be finite and between 0 and 1")]
    InvalidConfidence,
    /// A progress value must be within the inclusive percentage interval.
    #[error("progress must be between 0 and 100")]
    InvalidProgress,
    /// A bounding box dimension cannot be negative.
    #[error("bounding box dimensions cannot be negative")]
    InvalidBoundingBox,
    /// A page size must be positive.
    #[error("page dimensions must be greater than zero")]
    InvalidPageSize,
}

/// Source reference for an imported document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DocumentSource {
    /// A local file path and whether the source is currently available.
    Path { path: PathBuf, available: bool },
    /// An external reference and whether it is currently available.
    Reference { value: String, available: bool },
}

/// Input file kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileType {
    /// PDF document.
    Pdf,
    /// JPEG image.
    Jpeg,
    /// PNG image.
    Png,
    /// TIFF image.
    Tiff,
    /// WebP image.
    Webp,
    /// Other supported image or document type.
    Other,
}

/// A document imported into the application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    /// Stable document identifier.
    pub document_id: DocumentId,
    /// Source path or external reference.
    pub source: DocumentSource,
    /// Original file name supplied by the user.
    pub original_name: String,
    /// Detected file type.
    pub file_type: FileType,
    /// File size in bytes.
    pub file_size: u64,
    /// Number of pages in the source document.
    pub page_count: u32,
    /// Import timestamp in UTC.
    pub created_at: DateTime<Utc>,
    /// Pages belonging to this document.
    pub pages: Vec<DocumentPage>,
}

/// Pixel dimensions of a source page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageSize {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl PageSize {
    /// Creates positive page dimensions.
    pub fn new(width: u32, height: u32) -> Result<Self, ModelError> {
        if width == 0 || height == 0 {
            return Err(ModelError::InvalidPageSize);
        }
        Ok(Self { width, height })
    }
}

/// Original and preprocessing orientation of a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orientation {
    /// No rotation was applied.
    None,
    /// Rotated clockwise by 90 degrees.
    Clockwise90,
    /// Rotated by 180 degrees.
    Degrees180,
    /// Rotated counter-clockwise by 90 degrees.
    CounterClockwise90,
}

/// State of page preprocessing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreprocessingState {
    /// No preprocessing has run.
    Pending,
    /// Preprocessing is in progress.
    Processing,
    /// Preprocessing completed.
    Completed,
    /// Preprocessing failed.
    Failed,
}

/// A page in an imported document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentPage {
    /// Stable page identifier.
    pub page_id: PageId,
    /// Owning document identifier.
    pub document_id: DocumentId,
    /// One-based page number.
    pub page_number: u32,
    /// Source pixel dimensions.
    pub source_size: PageSize,
    /// Source and processed orientation.
    pub orientation: Orientation,
    /// Cached preview reference, not image bytes in UI state.
    pub preview_reference: Option<String>,
    /// Preprocessing lifecycle state.
    pub preprocessing_state: PreprocessingState,
}

/// Provider registry entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    /// Stable provider identifier.
    pub provider_id: ProviderId,
    /// Display name.
    pub name: String,
    /// Root endpoint used by the provider client.
    pub base_url: String,
    /// Models offered by this provider.
    pub models: Vec<OcrModel>,
}

/// Model capabilities registered for OCR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrCapabilities {
    /// Whether the model accepts vision input.
    pub vision_input: bool,
    /// Whether the model supports structured output.
    pub structured_output: bool,
    /// Whether the model can return bounding boxes.
    pub bounding_box: bool,
    /// Whether the model can return confidence values.
    pub confidence: bool,
    /// Optional context limit in tokens.
    pub context_limit: Option<u32>,
}

/// OCR model registry entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrModel {
    /// Stable model identifier.
    pub model_id: ModelId,
    /// Owning provider identifier.
    pub provider_id: ProviderId,
    /// Display name.
    pub name: String,
    /// Provider model version.
    pub version: String,
    /// Registered model capabilities.
    pub capabilities: OcrCapabilities,
}

/// OCR job lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OcrJobStatus {
    /// Waiting for execution.
    Queued,
    /// Currently executing.
    Running,
    /// Finished with a result.
    Completed,
    /// Finished with an error.
    Failed,
    /// Cancelled by a command.
    Cancelled,
}

/// A bounded percentage progress value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Progress(u8);

impl Progress {
    /// Creates a progress value from a percentage.
    pub const fn new(value: u8) -> Result<Self, ModelError> {
        if value > 100 {
            Err(ModelError::InvalidProgress)
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the percentage.
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// A typed application error that can be shown or retried safely.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppError {
    /// Error category used by recovery policy.
    pub kind: AppErrorKind,
    /// Safe human-readable detail without secrets or raw provider response.
    pub message: String,
}

/// Categories of recoverable application errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppErrorKind {
    /// Input or domain validation failed.
    Validation,
    /// Reading or writing a local resource failed.
    Io,
    /// A provider request failed.
    Network,
    /// A response could not be parsed.
    Parse,
    /// Authentication or credential lookup failed.
    Authentication,
    /// A task was cancelled.
    Cancelled,
    /// A result was older than the current revision.
    StaleResult,
    /// An error without a more specific category.
    Unknown,
}

/// An OCR job in runtime/history state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrJob {
    /// Stable job identifier.
    pub job_id: OcrJobId,
    /// Document being processed.
    pub document_id: DocumentId,
    /// Current lifecycle status.
    pub status: OcrJobStatus,
    /// Current bounded progress.
    pub progress: Progress,
    /// Current document processing revision.
    pub revision: u64,
    /// Start timestamp.
    pub started_at: Option<DateTime<Utc>>,
    /// Completion timestamp.
    pub completed_at: Option<DateTime<Utc>>,
    /// Safe recoverable error, when failed.
    pub error: Option<AppError>,
}

/// A field outside an extracted table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtractedField {
    /// Semantic field name.
    pub field_name: String,
    /// Original OCR text.
    pub value: String,
    /// One-based source page number.
    pub page_number: u32,
    /// Optional field bounding box.
    pub bounding_box: Option<BoundingBox>,
    /// Optional model confidence.
    pub confidence: Option<Confidence>,
}

/// Pixel bounding box relative to one page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundingBox {
    /// Horizontal pixel coordinate.
    pub x: u32,
    /// Vertical pixel coordinate.
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl BoundingBox {
    /// Creates a non-negative pixel bounding box.
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Result<Self, ModelError> {
        if width == 0 || height == 0 {
            return Err(ModelError::InvalidBoundingBox);
        }
        Ok(Self {
            x,
            y,
            width,
            height,
        })
    }
}

/// Confidence value in the inclusive unit interval.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Confidence(f64);

impl Confidence {
    /// Creates a finite confidence value between zero and one.
    pub fn new(value: f64) -> Result<Self, ModelError> {
        if value.is_finite() && (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(ModelError::InvalidConfidence)
        }
    }

    /// Returns the numeric confidence.
    pub const fn value(self) -> f64 {
        self.0
    }
}

/// A table extracted from one or more pages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtractedTable {
    /// Position of this table in the document result.
    pub table_index: u32,
    /// One-based pages containing this table.
    pub page_numbers: Vec<u32>,
    /// Number of rows in the first header section.
    pub header_row_count: u32,
    /// Number of repeated header rows.
    pub repeated_header_row_count: u32,
    /// Optional table bounding box.
    pub bounding_box: Option<BoundingBox>,
    /// Optional table confidence.
    pub confidence: Option<Confidence>,
    /// Dynamic table columns.
    pub columns: Vec<TableColumn>,
    /// Table rows in physical OCR order.
    pub rows: Vec<TableRow>,
}

/// A dynamic table column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableColumn {
    /// Position within the table, not a business identifier.
    pub column_index: u32,
    /// Optional OCR header label.
    pub label: Option<String>,
    /// Optional provider-inferred data type.
    pub data_type: Option<String>,
}

/// A physical table row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableRow {
    /// Position within the table, not a business identifier.
    pub row_index: u32,
    /// Header or data row.
    pub row_type: RowType,
    /// One-based page containing this row.
    pub page_number: u32,
    /// Optional row bounding box.
    pub bounding_box: Option<BoundingBox>,
    /// Optional row confidence.
    pub confidence: Option<Confidence>,
    /// Cells in this row.
    pub cells: Vec<TableCell>,
}

/// Allowed physical table row types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RowType {
    /// Header row.
    Header,
    /// Data row.
    Data,
}

/// A table cell value. Only cells may contain an integer value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TableCellValue {
    /// OCR text value.
    Text(String),
    /// Integer value returned by a structured provider.
    Integer(i64),
}

/// A physical table cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableCell {
    /// Owning physical row index.
    pub row_index: u32,
    /// Owning physical column index.
    pub column_index: u32,
    /// Text or integer cell value.
    pub value: TableCellValue,
    /// One-based page containing this cell.
    pub page_number: u32,
    /// Optional cell bounding box.
    pub bounding_box: Option<BoundingBox>,
    /// Number of rows covered by this cell.
    pub row_span: u32,
    /// Number of columns covered by this cell.
    pub column_span: u32,
    /// Optional cell confidence.
    pub confidence: Option<Confidence>,
}

/// Per-page result projection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageResult {
    /// One-based page number.
    pub page_number: u32,
    /// OCR text for the page.
    pub raw_text: Option<String>,
}

/// Provider-neutral canonical OCR result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanonicalOcrResult {
    /// Stable result version identifier.
    pub result_id: ResultId,
    /// Source document identifier.
    pub document_id: DocumentId,
    /// Producing job identifier.
    pub job_id: OcrJobId,
    /// Document processing revision.
    pub revision: u64,
    /// Full OCR text when available.
    pub raw_text: Option<String>,
    /// Extracted fields.
    pub fields: Vec<ExtractedField>,
    /// Extracted physical tables.
    pub tables: Vec<ExtractedTable>,
    /// Per-page result projections.
    pub page_results: Vec<PageResult>,
    /// Optional overall confidence.
    pub overall_confidence: Option<Confidence>,
    /// Safe warnings for review UI.
    pub warnings: Vec<String>,
    /// Creation timestamp in UTC.
    pub created_at: DateTime<Utc>,
}

/// Review status shown by history projections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewState {
    /// No manual review has been recorded.
    NotReviewed,
    /// A user has reviewed the result.
    Reviewed,
    /// A user marked the result for attention.
    NeedsAttention,
}

/// Lightweight history projection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Stable history identifier.
    pub history_id: HistoryId,
    /// Source document identifier.
    pub document_id: DocumentId,
    /// Latest job represented by this entry.
    pub latest_job_id: OcrJobId,
    /// Document type shown in history.
    pub document_type: FileType,
    /// Latest processing status.
    pub status: OcrJobStatus,
    /// Latest processing timestamp.
    pub processed_at: Option<DateTime<Utc>>,
    /// Latest result confidence.
    pub confidence: Option<Confidence>,
    /// Manual review projection.
    pub review_state: ReviewState,
}

/// Provider response envelope before normalization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProviderRawResponse {
    /// Provider-assigned request identifier.
    pub provider_request_id: Option<String>,
    /// Unstructured response content.
    pub content: Option<String>,
    /// Provider structured output.
    pub structured_output: Option<Value>,
    /// Optional usage metadata.
    pub usage: Option<Value>,
    /// Provider-specific non-secret metadata.
    pub provider_metadata: Option<Value>,
}

/// Structured output requested from a vision-language model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VLMExtractionResponse {
    /// Optional full OCR text.
    pub raw_text: Option<String>,
    /// Extracted fields outside tables.
    pub fields: Vec<ExtractedField>,
    /// Extracted physical tables.
    pub tables: Vec<ExtractedTable>,
}

id_type!(
    /// Identifier of an application event.
    EventId
);
id_type!(
    /// Identifier of an import request.
    RequestId
);
id_type!(
    /// Identifier of an export operation.
    ExportId
);

/// Output formats supported by the export boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportFormat {
    /// Provider-neutral structured JSON.
    Json,
    /// Raw OCR text.
    Txt,
    /// A flat CSV representation of one table.
    Csv,
}

/// Origin of an application event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventSource {
    /// Document import workflow.
    DocumentStore,
    /// OCR execution coordinator.
    OcrCoordinator,
    /// OCR result store.
    OcrResultStore,
    /// Settings store.
    SettingsStore,
    /// Provider registry store.
    ProviderRegistryStore,
    /// History store.
    HistoryStore,
    /// Export workflow.
    ExportCoordinator,
}

/// The minimal typed payload carried by an application event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ApplicationEventPayload {
    /// A document import failed before a document was committed.
    DocumentImportFailed {
        request_id: RequestId,
        error_kind: AppErrorKind,
    },
    /// A document was imported.
    DocumentImported {
        document_id: DocumentId,
        page_count: u32,
    },
    /// An OCR job was queued.
    OcrJobQueued {
        job_id: OcrJobId,
        document_id: DocumentId,
        revision: u64,
    },
    /// An OCR job started.
    OcrJobStarted {
        job_id: OcrJobId,
        document_id: DocumentId,
        revision: u64,
    },
    /// OCR progress changed.
    OcrJobProgressed {
        job_id: OcrJobId,
        document_id: DocumentId,
        revision: u64,
        progress: Progress,
    },
    /// An OCR result was accepted.
    OcrJobCompleted {
        job_id: OcrJobId,
        document_id: DocumentId,
        revision: u64,
        result_id: ResultId,
    },
    /// An OCR job failed.
    OcrJobFailed {
        job_id: OcrJobId,
        document_id: DocumentId,
        revision: u64,
        error_kind: AppErrorKind,
    },
    /// An OCR job was cancelled.
    OcrJobCancelled {
        job_id: OcrJobId,
        document_id: DocumentId,
        revision: u64,
    },
    /// A result version was persisted.
    OcrResultSaved {
        result_id: ResultId,
        document_id: DocumentId,
        revision: u64,
    },
    /// Persisting a result failed.
    OcrResultSaveFailed {
        document_id: DocumentId,
        revision: u64,
        error_kind: AppErrorKind,
    },
    /// An export completed successfully.
    ExportCompleted {
        export_id: ExportId,
        result_id: ResultId,
        format: ExportFormat,
    },
    /// An export failed.
    ExportFailed {
        export_id: ExportId,
        result_id: ResultId,
        format: ExportFormat,
        error_kind: AppErrorKind,
    },
    /// Committed settings changed.
    SettingsCommitted {
        settings_revision: u64,
        changed_sections: Vec<String>,
    },
    /// Provider registry changed.
    ProviderRegistryChanged { registry_revision: u64 },
    /// A history projection changed.
    HistoryEntryChanged {
        history_id: HistoryId,
        document_id: DocumentId,
    },
    /// A history projection was deleted.
    HistoryEntryDeleted {
        history_id: HistoryId,
        document_id: DocumentId,
    },
}

/// Application event envelope used between runtime stores and workflows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplicationEvent {
    /// Stable event identifier for idempotent consumers.
    pub event_id: EventId,
    /// UTC time at which the event was created.
    pub occurred_at: DateTime<Utc>,
    /// Component that published the event.
    pub source: EventSource,
    /// Typed event payload.
    pub payload: ApplicationEventPayload,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_number_validation_rejects_zero() {
        assert_eq!(ModelError::InvalidPageNumber, page_number(0).unwrap_err());
    }

    #[test]
    fn confidence_validation_rejects_values_outside_unit_interval() {
        assert!(Confidence::new(1.01).is_err());
        assert!(Confidence::new(-0.01).is_err());
    }

    #[test]
    fn confidence_validation_accepts_interval_boundaries() {
        assert_eq!(Confidence::new(0.0).unwrap().value(), 0.0);
        assert_eq!(Confidence::new(1.0).unwrap().value(), 1.0);
    }

    #[test]
    fn page_size_validation_rejects_zero_dimensions() {
        assert!(PageSize::new(0, 100).is_err());
        assert!(PageSize::new(100, 0).is_err());
    }

    #[test]
    fn table_cell_serializes_as_string_or_integer() {
        let text = serde_json::to_value(TableCellValue::Text("42".to_owned())).unwrap();
        let integer = serde_json::to_value(TableCellValue::Integer(42)).unwrap();
        assert_eq!(text, Value::String("42".to_owned()));
        assert_eq!(integer, Value::from(42));
    }

    #[test]
    fn runtime_ids_are_not_equal_when_created_separately() {
        assert_ne!(DocumentId::new(), DocumentId::new());
    }

    fn page_number(value: u32) -> Result<u32, ModelError> {
        if value == 0 {
            Err(ModelError::InvalidPageNumber)
        } else {
            Ok(value)
        }
    }
}
