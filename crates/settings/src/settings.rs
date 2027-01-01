use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ThemePreference;

/// Language identifiers supported by the application interface and OCR defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Language {
    /// English (`en-US`).
    #[default]
    English,
    /// Vietnamese (`vi-VN`).
    Vietnamese,
}

/// Recognition models exposed by the Settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RecognitionModel {
    /// The initial invoice and receipt model.
    #[default]
    InvoiceReceiptV3_2,
}

/// Protocol used by a configured third-party OCR provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ProviderProtocol {
    /// OpenAI-compatible chat completion protocol.
    #[default]
    OpenAiCompatible,
}

/// Output tab selected after OCR completes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OutputTab {
    /// Show extracted plain text first.
    #[default]
    PlainText,
    /// Show the canonical JSON result first.
    Json,
}

/// JSON formatting mode used by the export/output view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum JsonFormatting {
    /// Indent JSON with two spaces.
    #[default]
    PrettyPrinted,
    /// Emit compact JSON.
    Compact,
}

/// Non-secret metadata for one configured OCR provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderSettings {
    /// User-facing provider name.
    pub name: String,
    /// Provider API protocol.
    pub protocol: ProviderProtocol,
    /// HTTPS endpoint used by the provider adapter.
    pub base_url: String,
    /// Provider model identifier.
    pub model_id: String,
    /// Whether a credential exists in the OS credential store.
    pub api_key_configured: bool,
    /// Whether this provider can be selected for OCR.
    pub enabled: bool,
}

/// Committed application settings read by application services.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsSnapshot {
    /// Theme preference committed by the user.
    pub theme_preference: ThemePreference,
    /// Default OCR recognition model.
    pub recognition_model: RecognitionModel,
    /// Default OCR language.
    pub language: Language,
    /// Whether OCR starts automatically after upload.
    pub auto_run_ocr: bool,
    /// Whether bounding boxes are shown after extraction.
    pub show_bounding_box_overlays: bool,
    /// Whether third-party/custom providers are enabled.
    pub third_party_providers_enabled: bool,
    /// Configured provider metadata; credentials remain in the keyring.
    pub providers: Vec<ProviderSettings>,
    /// Minimum accepted scan resolution in DPI.
    pub minimum_scan_resolution_dpi: u16,
    /// Confidence warning threshold in hundredths of a percent (`8500` = `85.0%`).
    pub confidence_warning_threshold_basis_points: u16,
    /// Whether automatic deskew and perspective correction is enabled.
    pub auto_deskew: bool,
    /// Default output tab.
    pub default_output_tab: OutputTab,
    /// JSON formatting mode.
    pub json_formatting: JsonFormatting,
    /// Whether JSON output includes bounding-box coordinates.
    pub include_bounding_box_coordinates: bool,
    /// Monotonically increasing committed revision.
    pub revision: u64,
}

impl Default for SettingsSnapshot {
    fn default() -> Self {
        Self {
            theme_preference: ThemePreference::System,
            recognition_model: RecognitionModel::default(),
            language: Language::default(),
            auto_run_ocr: true,
            show_bounding_box_overlays: true,
            third_party_providers_enabled: false,
            providers: Vec::new(),
            minimum_scan_resolution_dpi: 150,
            confidence_warning_threshold_basis_points: 8500,
            auto_deskew: true,
            default_output_tab: OutputTab::default(),
            json_formatting: JsonFormatting::default(),
            include_bounding_box_coordinates: false,
            revision: 0,
        }
    }
}

/// Editable settings owned by `SettingsView`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsDraft {
    /// Theme preference being edited.
    pub theme_preference: ThemePreference,
    /// Default OCR recognition model being edited.
    pub recognition_model: RecognitionModel,
    /// Default OCR language being edited.
    pub language: Language,
    /// Whether OCR should start automatically after upload.
    pub auto_run_ocr: bool,
    /// Whether bounding boxes should be shown after extraction.
    pub show_bounding_box_overlays: bool,
    /// Whether third-party/custom providers are enabled.
    pub third_party_providers_enabled: bool,
    /// Configured provider metadata; credentials are never included.
    pub providers: Vec<ProviderSettings>,
    /// Minimum accepted scan resolution in DPI.
    pub minimum_scan_resolution_dpi: u16,
    /// Confidence warning threshold in hundredths of a percent.
    pub confidence_warning_threshold_basis_points: u16,
    /// Whether automatic deskew and perspective correction is enabled.
    pub auto_deskew: bool,
    /// Default output tab.
    pub default_output_tab: OutputTab,
    /// JSON formatting mode.
    pub json_formatting: JsonFormatting,
    /// Whether JSON output includes bounding-box coordinates.
    pub include_bounding_box_coordinates: bool,
}

impl From<&SettingsSnapshot> for SettingsDraft {
    fn from(snapshot: &SettingsSnapshot) -> Self {
        Self {
            theme_preference: snapshot.theme_preference,
            recognition_model: snapshot.recognition_model,
            language: snapshot.language,
            auto_run_ocr: snapshot.auto_run_ocr,
            show_bounding_box_overlays: snapshot.show_bounding_box_overlays,
            third_party_providers_enabled: snapshot.third_party_providers_enabled,
            providers: snapshot.providers.clone(),
            minimum_scan_resolution_dpi: snapshot.minimum_scan_resolution_dpi,
            confidence_warning_threshold_basis_points: snapshot
                .confidence_warning_threshold_basis_points,
            auto_deskew: snapshot.auto_deskew,
            default_output_tab: snapshot.default_output_tab,
            json_formatting: snapshot.json_formatting,
            include_bounding_box_coordinates: snapshot.include_bounding_box_coordinates,
        }
    }
}

impl SettingsDraft {
    fn validate(&self) -> Result<(), SettingsError> {
        if self.minimum_scan_resolution_dpi == 0 {
            return Err(SettingsError::InvalidScanResolution);
        }
        if self.confidence_warning_threshold_basis_points > 10_000 {
            return Err(SettingsError::InvalidConfidenceThreshold);
        }
        for provider in &self.providers {
            if provider.name.trim().is_empty() {
                return Err(SettingsError::EmptyProviderName);
            }
            if !provider.base_url.starts_with("https://") {
                return Err(SettingsError::InvalidProviderUrl);
            }
            if provider.model_id.trim().is_empty() {
                return Err(SettingsError::EmptyProviderModel);
            }
        }
        Ok(())
    }
}

/// Settings validation or commit failures.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SettingsError {
    /// The scan resolution cannot be zero.
    #[error("minimum scan resolution must be greater than zero")]
    InvalidScanResolution,
    /// Confidence must be between 0.00% and 100.00%.
    #[error("confidence warning threshold must be between 0.00% and 100.00%")]
    InvalidConfidenceThreshold,
    /// A provider name is required.
    #[error("provider name cannot be empty")]
    EmptyProviderName,
    /// Provider endpoints must use HTTPS.
    #[error("provider endpoint must use HTTPS")]
    InvalidProviderUrl,
    /// A provider model identifier is required.
    #[error("provider model identifier cannot be empty")]
    EmptyProviderModel,
}

/// In-memory owner of committed settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsStore {
    snapshot: SettingsSnapshot,
}

impl Default for SettingsStore {
    fn default() -> Self {
        Self::new(SettingsSnapshot::default())
    }
}

impl SettingsStore {
    /// Creates a store with an already committed snapshot.
    pub const fn new(snapshot: SettingsSnapshot) -> Self {
        Self { snapshot }
    }

    /// Returns the committed settings snapshot.
    pub const fn snapshot(&self) -> &SettingsSnapshot {
        &self.snapshot
    }

    /// Validates and commits a draft as the next settings revision.
    pub fn save(&mut self, draft: SettingsDraft) -> Result<SettingsSnapshot, SettingsError> {
        draft.validate()?;
        let snapshot = SettingsSnapshot {
            theme_preference: draft.theme_preference,
            recognition_model: draft.recognition_model,
            language: draft.language,
            auto_run_ocr: draft.auto_run_ocr,
            show_bounding_box_overlays: draft.show_bounding_box_overlays,
            third_party_providers_enabled: draft.third_party_providers_enabled,
            providers: draft.providers,
            minimum_scan_resolution_dpi: draft.minimum_scan_resolution_dpi,
            confidence_warning_threshold_basis_points: draft
                .confidence_warning_threshold_basis_points,
            auto_deskew: draft.auto_deskew,
            default_output_tab: draft.default_output_tab,
            json_formatting: draft.json_formatting,
            include_bounding_box_coordinates: draft.include_bounding_box_coordinates,
            revision: self.snapshot.revision.saturating_add(1),
        };
        self.snapshot = snapshot.clone();
        Ok(snapshot)
    }
}

/// GPUI application settings initializer.
pub struct AppSettings;

impl AppSettings {
    /// Initializes global theme settings.
    pub fn new(cx: &mut gpui_kit::App) -> gpui_kit::Result<Self> {
        crate::theme::init(cx)?;
        Ok(Self)
    }
}

impl gpui_kit::Global for AppSettings {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_save_increments_revision() {
        let mut store = SettingsStore::default();
        let mut draft = SettingsDraft::from(store.snapshot());
        draft.theme_preference = ThemePreference::Dark;
        draft.language = Language::Vietnamese;
        draft.auto_run_ocr = false;

        let snapshot = store.save(draft).expect("valid settings fixture");

        assert_eq!(snapshot.revision, 1);
        assert_eq!(store.snapshot(), &snapshot);
    }

    #[test]
    fn invalid_settings_keep_previous_snapshot() {
        let mut store = SettingsStore::default();
        let previous = store.snapshot().clone();
        let mut draft = SettingsDraft::from(&previous);
        draft.minimum_scan_resolution_dpi = 0;

        let result = store.save(draft);

        assert_eq!(result.unwrap_err(), SettingsError::InvalidScanResolution);
        assert_eq!(store.snapshot(), &previous);
    }

    #[test]
    fn provider_validation_rejects_non_https_endpoints() {
        let mut store = SettingsStore::default();
        let mut draft = SettingsDraft::from(store.snapshot());
        draft.providers.push(ProviderSettings {
            name: "Local provider".to_owned(),
            protocol: ProviderProtocol::OpenAiCompatible,
            base_url: "http://localhost/v1".to_owned(),
            model_id: "model".to_owned(),
            api_key_configured: false,
            enabled: false,
        });

        assert_eq!(
            store.save(draft).unwrap_err(),
            SettingsError::InvalidProviderUrl
        );
    }
}
