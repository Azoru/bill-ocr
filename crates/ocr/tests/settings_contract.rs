use std::path::PathBuf;

use ocr::{DEFAULT_DEEPINFRA_MODEL, DeepInfraConfig, OcrProvider, OcrRequest, OcrSettings};

#[test]
fn defaults_select_deepinfra_and_the_existing_model() {
    let settings = OcrSettings::default();
    assert_eq!(settings.provider(), OcrProvider::DeepInfra);
    assert_eq!(settings.model(), DEFAULT_DEEPINFRA_MODEL);
    assert_eq!(settings.queue_config().max_concurrent_requests(), 2);
    assert_eq!(settings.queue_config().requests_per_minute(), 10);
}

#[test]
fn unsupported_provider_cannot_become_an_active_configuration() {
    assert!(OcrProvider::DeepInfra.is_supported());
    assert!(!OcrProvider::OpenRouter.is_supported());
    assert!(OcrSettings::new(OcrProvider::OpenRouter, "model", 2, 10).is_err());
}

#[test]
fn model_must_not_be_blank() {
    for model in ["", " ", "\n\t"] {
        assert!(OcrSettings::new(OcrProvider::DeepInfra, model, 2, 10).is_err());
    }
}

#[test]
fn queue_limits_must_be_positive() {
    assert!(OcrSettings::new(OcrProvider::DeepInfra, "model", 0, 10).is_err());
    assert!(OcrSettings::new(OcrProvider::DeepInfra, "model", 2, 0).is_err());
}

#[test]
fn preferences_round_trip_without_losing_unicode_model_text() {
    let original = OcrSettings::new(OcrProvider::DeepInfra, "mô-hình-ễ-😀", 3, 25).unwrap();
    let json = serde_json::to_string(&original).unwrap();
    let restored: OcrSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(restored, original);
}

#[test]
fn deserialization_cannot_bypass_configuration_validation() {
    let valid = serde_json::to_value(OcrSettings::default()).unwrap();
    for (field, invalid) in [
        ("provider", serde_json::json!("openrouter")),
        ("model", serde_json::json!("")),
        ("concurrency", serde_json::json!(0)),
        ("requests_per_minute", serde_json::json!(0)),
    ] {
        let mut value = valid.clone();
        value[field] = invalid;
        assert!(
            serde_json::from_value::<OcrSettings>(value).is_err(),
            "invalid {field} was accepted"
        );
    }
}

#[test]
fn deepinfra_debug_does_not_disclose_the_key() {
    let fake_key = "test-only-secret-never-send";
    let config = DeepInfraConfig::new(fake_key).unwrap();
    assert!(
        !format!("{config:?}").contains(fake_key),
        "Debug must redact credentials"
    );
}

#[test]
fn request_owns_the_source_path_and_has_stable_unique_identity() {
    let source = PathBuf::from("ảnh/phiếu-ễ-😀.png");
    let first = OcrRequest::new(source.clone());
    let first_id = first.id();
    let second = OcrRequest::new(source.clone());

    assert_eq!(first.image_path(), source.as_path());
    assert_eq!(first.id(), first_id);
    assert_ne!(first.id(), second.id());
}
