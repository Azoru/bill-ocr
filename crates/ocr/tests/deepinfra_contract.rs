//! Các kiểm thử hợp đồng cho module tương ứng; kiểm tra đầu ra quan sát được thay vì triển khai nội bộ. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use ocr::{DEFAULT_DEEPINFRA_MODEL, SUPPORTED_OCR_MODELS, DeepInfraConfig, DeepInfraError, OcrDocument, parse_document};

// Hàm `minimal_document_json` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `minimal_document_json` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn minimal_document_json() -> &'static str {
    r#"{
        "document_metadata": {
            "title": null,
            "issued_date": null,
            "issuer_name": null,
            "has_national_header": false,
            "national_header": null,
            "has_national_motto": false,
            "national_motto": null
        },
        "pages": [{"page_index": 0, "width": 800, "height": 1000}],
        "tables": [{
            "table_index": 0,
            "page_index": 0,
            "bbox": [0, 0, 800, 1000],
            "columns": [
                {"column_index": 0, "name": null, "bbox": [0, 0, 400, 1000]},
                {"column_index": 1, "name": null, "bbox": [400, 0, 800, 1000]}
            ],
            "row_count": 3,
            "rows": [{
                "row_index": 1,
                "page_index": 0,
                "bbox": [0, 100, 800, 200],
                "cells": [
                    {"column_index": 0, "row_span": 2, "col_span": 1, "value": null, "bbox": [0, 100, 400, 300]},
                    {"column_index": 1, "row_span": 1, "col_span": 1, "value": {"value": "Bút", "confidence": 0.90, "bbox": [410, 110, 500, 140]}, "bbox": [400, 100, 800, 200]}
                ]
            }]
        }],
        "footer": {"key_value_pairs": [], "signature_regions": [], "text_regions": []}
    }"#
}

// Hàm `default_deepinfra_config_uses_qwen_235b_and_zero_temperature` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `default_deepinfra_config_uses_qwen_235b_and_zero_temperature` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn default_deepinfra_config_uses_qwen_235b_and_zero_temperature() {
    let config = DeepInfraConfig::new("test-key").expect("valid DeepInfra config");

    assert_eq!(config.model(), DEFAULT_DEEPINFRA_MODEL);
    assert_eq!(config.model(), "Qwen/Qwen3-VL-235B-A22B-Instruct");
    assert!(SUPPORTED_OCR_MODELS.contains(&(config.model(), DEFAULT_DEEPINFRA_MODEL)));
    assert_eq!(config.temperature(), 0.0);
}

// Hàm `structured_document_preserves_sparse_rows_null_cells_and_merge_spans` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_preserves_sparse_rows_null_cells_and_merge_spans` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_preserves_sparse_rows_null_cells_and_merge_spans() {
    let document: OcrDocument = parse_document(minimal_document_json()).expect("valid document");
    let table = &document.tables()[0];
    let row = &table.rows()[0];

    assert_eq!(table.row_count(), 3);
    assert_eq!(row.row_index(), 1);
    assert!(row.cells()[0].value().is_none());
    assert_eq!(row.cells()[0].row_span(), 2);
    assert_eq!(row.cells()[1].value().unwrap().value(), Some("Bút"));
}

// Hàm `parser_rejects_invalid_confidence_and_bbox` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `parser_rejects_invalid_confidence_and_bbox` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn parser_rejects_invalid_confidence_and_bbox() {
    let invalid_confidence = minimal_document_json().replace("0.90", "1.01");
    assert!(matches!(
        parse_document(&invalid_confidence),
        Err(DeepInfraError::InvalidResponse(_))
    ));

    let invalid_bbox =
        minimal_document_json().replace("[410, 110, 500, 140]", "[500, 110, 410, 140]");
    assert!(matches!(
        parse_document(&invalid_bbox),
        Err(DeepInfraError::InvalidResponse(_))
    ));
}

// Hàm `prompts_require_character_confidence_null_cells_and_compact_json` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `prompts_require_character_confidence_null_cells_and_compact_json` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn prompts_require_character_confidence_null_cells_and_compact_json() {
    assert!(ocr::DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("đọc đúng từng ký tự"));
    assert!(ocr::DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("value là null"));
    assert!(ocr::DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("JSON compact"));
}
