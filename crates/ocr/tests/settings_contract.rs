//! Các kiểm thử hợp đồng cho module tương ứng; kiểm tra đầu ra quan sát được thay vì triển khai nội bộ. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::path::PathBuf;

use ocr::{DEFAULT_DEEPINFRA_MODEL, DeepInfraConfig, OcrProvider, OcrRequest, OcrSettings};

// Hàm `defaults_select_deepinfra_and_the_existing_model` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `defaults_select_deepinfra_and_the_existing_model` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn defaults_select_deepinfra_and_the_existing_model() {
    let settings = OcrSettings::default();
    assert_eq!(settings.provider(), OcrProvider::DeepInfra);
    assert_eq!(settings.model(), DEFAULT_DEEPINFRA_MODEL);
    assert_eq!(settings.queue_config().max_concurrent_requests(), 2);
    assert_eq!(settings.queue_config().requests_per_minute(), 10);
}

// Hàm `unsupported_provider_cannot_become_an_active_configuration` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `unsupported_provider_cannot_become_an_active_configuration` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn unsupported_provider_cannot_become_an_active_configuration() {
    assert!(OcrProvider::DeepInfra.is_supported());
    assert!(!OcrProvider::OpenRouter.is_supported());
    assert!(OcrSettings::new(OcrProvider::OpenRouter, "model", 2, 10).is_err());
}

// Hàm `model_must_not_be_blank` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `model_must_not_be_blank` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn model_must_not_be_blank() {
    for model in ["", " ", "\n\t"] {
        assert!(OcrSettings::new(OcrProvider::DeepInfra, model, 2, 10).is_err());
    }
}

// Hàm `queue_limits_must_be_positive` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `queue_limits_must_be_positive` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn queue_limits_must_be_positive() {
    assert!(OcrSettings::new(OcrProvider::DeepInfra, "model", 0, 10).is_err());
    assert!(OcrSettings::new(OcrProvider::DeepInfra, "model", 2, 0).is_err());
}

// Hàm `preferences_round_trip_without_losing_unicode_model_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `preferences_round_trip_without_losing_unicode_model_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn preferences_round_trip_without_losing_unicode_model_text() {
    let original = OcrSettings::new(OcrProvider::DeepInfra, "mô-hình-ễ-😀", 3, 25).unwrap();
    let json = serde_json::to_string(&original).unwrap();
    let restored: OcrSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(restored, original);
}

// Hàm `deserialization_cannot_bypass_configuration_validation` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `deserialization_cannot_bypass_configuration_validation` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `deepinfra_debug_does_not_disclose_the_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `deepinfra_debug_does_not_disclose_the_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn deepinfra_debug_does_not_disclose_the_key() {
    let fake_key = "test-only-secret-never-send";
    let config = DeepInfraConfig::new(fake_key).unwrap();
    assert!(
        !format!("{config:?}").contains(fake_key),
        "Debug must redact credentials"
    );
}

// Hàm `request_owns_the_source_path_and_has_stable_unique_identity` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `request_owns_the_source_path_and_has_stable_unique_identity` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
