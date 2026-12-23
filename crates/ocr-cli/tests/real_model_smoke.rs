//! Các kiểm thử hợp đồng cho module tương ứng; kiểm tra đầu ra quan sát được thay vì triển khai nội bộ. Crate liên quan: `ocr-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::path::Path;

use ocr_cli::deepinfra::{DeepInfraConfig, run_deepinfra};
use ocr_cli::pipeline::{OcrPipeline, resolve_dictionary_path};

// Hàm `real_ppocrv6_pipeline_returns_report_for_local_fixture` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `real_ppocrv6_pipeline_returns_report_for_local_fixture` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
#[ignore = "requires local PP-OCRv6 ONNX models and a fixture image"]
fn real_ppocrv6_pipeline_returns_report_for_local_fixture() {
    let detector = required_path("OCR_CLI_DET_MODEL");
    let recognizer = required_path("OCR_CLI_REC_MODEL");
    let image = required_path("OCR_CLI_IMAGE");
    let dictionary = std::env::var_os("OCR_CLI_DICTIONARY")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| resolve_dictionary_path(None, &recognizer));

    let mut pipeline = OcrPipeline::load(&detector, &recognizer, &dictionary)
        .expect("load local PP-OCRv6 models and dictionary");
    let report = pipeline.run(&image).expect("run local OCR fixture");

    assert!(report.image_width > 0);
    assert!(report.image_height > 0);
    assert!(report.timings_ms.contains_key("detection"));
    assert!(report.timings_ms.contains_key("recognition"));
}

// Hàm `real_deepinfra_backend_returns_structured_report_for_local_fixture` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `real_deepinfra_backend_returns_structured_report_for_local_fixture` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
#[ignore = "requires DEEPINFRA_API_KEY and a fixture image"]
fn real_deepinfra_backend_returns_structured_report_for_local_fixture() {
    let image = required_path("OCR_CLI_IMAGE");
    let config = DeepInfraConfig::from_environment(None)
        .expect("set DEEPINFRA_API_KEY to run this ignored smoke test");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("build Tokio runtime");
    let started = std::time::Instant::now();
    let report = runtime
        .block_on(run_deepinfra(&config, &image))
        .expect("run DeepInfra fixture");
    let elapsed_ms = started.elapsed().as_secs_f64() * 1_000.0;

    assert!(!report.text.is_empty());
    assert_eq!(report.backend, "deepinfra");
    assert!(!report.model.is_empty());
    let request_ms = report.timings_ms.get("request").expect("request timing");
    let total_ms = report.timings_ms.get("total").expect("total timing");
    assert!(total_ms.is_finite() && *total_ms > 0.0);
    assert!(total_ms >= request_ms);
    assert!(*total_ms <= elapsed_ms);
}

// Hàm `required_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `required_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn required_path(variable: &str) -> std::path::PathBuf {
    let path = std::env::var_os(variable)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| panic!("set {variable} to run this ignored smoke test"));
    assert!(
        Path::new(&path).is_file(),
        "{variable} must point to a file: {}",
        path.display()
    );
    path
}
