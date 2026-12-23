//! Các kiểm thử hợp đồng cho module tương ứng; kiểm tra đầu ra quan sát được thay vì triển khai nội bộ. Crate liên quan: `ocr-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::path::Path;

use ocr_cli::deepinfra::{
    DEEPINFRA_BASE_URL, DEFAULT_DEEPINFRA_HUMAN_PROMPT, DEFAULT_DEEPINFRA_MODEL,
    DEFAULT_DEEPINFRA_SYSTEM_PROMPT, DEFAULT_DEEPINFRA_TEMPERATURE, DeepInfraConfig,
    DeepInfraError, DeepInfraReport, build_image_data_url, image_mime_type,
    parse_and_finalize_document, structured_output_schema,
};

// Hàm `deepinfra_defaults_use_openai_compatible_endpoint_and_qwen_vl_model` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `deepinfra_defaults_use_openai_compatible_endpoint_and_qwen_vl_model` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn deepinfra_defaults_use_openai_compatible_endpoint_and_qwen_vl_model() {
    assert_eq!(DEEPINFRA_BASE_URL, "https://api.deepinfra.com/v1/openai");
    assert_eq!(DEFAULT_DEEPINFRA_MODEL, "Qwen/Qwen3-VL-30B-A3B-Instruct");
}

// Hàm `image_mime_type_accepts_supported_invoice_formats` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `image_mime_type_accepts_supported_invoice_formats` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn image_mime_type_accepts_supported_invoice_formats() {
    assert_eq!(image_mime_type(Path::new("receipt.png")), Some("image/png"));
    assert_eq!(
        image_mime_type(Path::new("receipt.JPG")),
        Some("image/jpeg")
    );
    assert_eq!(
        image_mime_type(Path::new("receipt.jpeg")),
        Some("image/jpeg")
    );
    assert_eq!(image_mime_type(Path::new("receipt.pdf")), None);
}

// Hàm `image_data_url_contains_mime_and_base64_payload` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `image_data_url_contains_mime_and_base64_payload` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn image_data_url_contains_mime_and_base64_payload() {
    let data_url = build_image_data_url("image/png", &[0, 1, 2, 255]);

    assert_eq!(data_url, "data:image/png;base64,AAEC/w==");
}

// Hàm `deepinfra_configuration_requires_non_empty_api_key_and_model` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `deepinfra_configuration_requires_non_empty_api_key_and_model` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn deepinfra_configuration_requires_non_empty_api_key_and_model() {
    assert!(matches!(
        DeepInfraConfig::new("", DEFAULT_DEEPINFRA_MODEL),
        Err(DeepInfraError::MissingApiKey)
    ));
    assert!(matches!(
        DeepInfraConfig::new("secret", ""),
        Err(DeepInfraError::InvalidModel)
    ));

    let config = DeepInfraConfig::new("secret", DEFAULT_DEEPINFRA_MODEL)
        .expect("valid DeepInfra configuration");
    assert_eq!(config.model(), DEFAULT_DEEPINFRA_MODEL);
}

// Hàm `deepinfra_defaults_to_deterministic_temperature_without_streaming` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `deepinfra_defaults_to_deterministic_temperature_without_streaming` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn deepinfra_defaults_to_deterministic_temperature_without_streaming() {
    let config = DeepInfraConfig::new("secret", DEFAULT_DEEPINFRA_MODEL)
        .expect("valid DeepInfra configuration");

    assert_eq!(DEFAULT_DEEPINFRA_TEMPERATURE, 0.0);
    assert_eq!(config.temperature(), DEFAULT_DEEPINFRA_TEMPERATURE);
    assert!(!config.streaming());
}

// Hàm `deepinfra_accepts_temperature_boundaries_and_rejects_out_of_range_values` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `deepinfra_accepts_temperature_boundaries_and_rejects_out_of_range_values` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn deepinfra_accepts_temperature_boundaries_and_rejects_out_of_range_values() {
    assert!(
        DeepInfraConfig::new_with_options("secret", DEFAULT_DEEPINFRA_MODEL, 0.0, false, 3).is_ok()
    );
    assert!(
        DeepInfraConfig::new_with_options("secret", DEFAULT_DEEPINFRA_MODEL, 2.0, true, 3).is_ok()
    );
    assert!(
        DeepInfraConfig::new_with_options("secret", DEFAULT_DEEPINFRA_MODEL, -0.1, false, 3)
            .is_err()
    );
    assert!(
        DeepInfraConfig::new_with_options("secret", DEFAULT_DEEPINFRA_MODEL, 2.1, false, 3)
            .is_err()
    );
}

// Hàm `streamed_text_chunks_are_joined_in_arrival_order` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `streamed_text_chunks_are_joined_in_arrival_order` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn streamed_text_chunks_are_joined_in_arrival_order() {
    let chunks = [Some("{\"text\":"), Some("\"Hóa đơn\"}"), None];

    assert_eq!(
        ocr_cli::deepinfra::join_stream_chunks(chunks),
        "{\"text\":\"Hóa đơn\"}"
    );
}

// Hàm `deepinfra_prompts_are_fixed_internal_vietnamese_ocr_instructions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `deepinfra_prompts_are_fixed_internal_vietnamese_ocr_instructions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn deepinfra_prompts_are_fixed_internal_vietnamese_ocr_instructions() {
    assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("Bối cảnh:"));
    assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("Vai trò:"));
    assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("Persona:"));
    assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("Chỉ trả về JSON đúng theo schema"));
    assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("JSON compact"));
    assert!(DEFAULT_DEEPINFRA_HUMAN_PROMPT.contains("ảnh chứng từ đính kèm"));
    assert!(DEFAULT_DEEPINFRA_HUMAN_PROMPT.contains("JSON Schema"));
    for instruction in [
        "kích thước pixel thật",
        "quét toàn bộ text nhìn thấy",
        "không đặt tên tạm",
        "giữ toàn bộ hình học",
        "cell không đọc được dùng value là null",
        "không dùng wrapper giả",
        "tự kiểm tra bounds",
        "row_count - số dòng có nội dung",
        "dòng trống hoàn toàn không đưa vào rows",
        "chữ khó đọc không phải dòng trống",
        "sửa lại hệ tọa độ",
    ] {
        assert!(
            DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains(instruction)
                || DEFAULT_DEEPINFRA_HUMAN_PROMPT.contains(instruction),
            "prompt is missing instruction: {instruction}"
        );
    }
}

// Hàm `deepinfra_prompts_include_few_shot_table_extraction_example` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `deepinfra_prompts_include_few_shot_table_extraction_example` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn deepinfra_prompts_include_few_shot_table_extraction_example() {
    for example_fragment in [
        "Ví dụ few-shot",
        "Tên hàng hóa",
        "Bút bi Thiên Long",
        "value là null",
        "row_span",
        "key_value_pairs",
        "dòng trống hoàn toàn",
        "confidence dưới 0.5",
        "row_count vẫn tính cả dòng trống",
    ] {
        assert!(
            DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains(example_fragment)
                || DEFAULT_DEEPINFRA_HUMAN_PROMPT.contains(example_fragment),
            "prompt is missing few-shot example fragment: {example_fragment}"
        );
    }
}

// Hàm `structured_schema_uses_compact_value_confidence_bbox_wrappers` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_schema_uses_compact_value_confidence_bbox_wrappers` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_schema_uses_compact_value_confidence_bbox_wrappers() {
    let schema = structured_output_schema();
    let metadata_field = &schema["properties"]["document_metadata"]["properties"]["title"];
    let cell_value = &schema["properties"]["tables"]["items"]["properties"]["rows"]["items"]["properties"]
        ["cells"]["items"]["properties"]["value"];
    let footer_value = &schema["properties"]["footer"]["properties"]["key_value_pairs"]["items"]["properties"]
        ["value"];

    for wrapper in [metadata_field, cell_value, footer_value] {
        let object = wrapper
            .get("anyOf")
            .and_then(serde_json::Value::as_array)
            .and_then(|schemas| schemas.iter().find(|schema| schema["type"] == "object"))
            .unwrap_or(wrapper);
        assert_eq!(
            object["required"],
            serde_json::json!(["value", "confidence", "bbox"])
        );
        assert!(object["properties"]["value"].is_object());
        assert!(object["properties"]["confidence"].is_object());
        assert!(object["properties"]["bbox"].is_object());
        assert!(object["properties"].get("source").is_none());
        assert!(object["properties"].get("text").is_none());
    }
}

// Hàm `structured_schema_describes_document_pages_tables_and_footer` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_schema_describes_document_pages_tables_and_footer` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_schema_describes_document_pages_tables_and_footer() {
    let schema = structured_output_schema();

    assert_eq!(schema["type"], "object");
    assert_eq!(schema["additionalProperties"], false);
    for group in ["document_metadata", "pages", "tables", "footer"] {
        assert!(
            schema["required"]
                .as_array()
                .unwrap()
                .iter()
                .any(|value| value == group)
        );
        assert!(schema["properties"][group].is_object());
    }
    for field in [
        "title",
        "issued_date",
        "issuer_name",
        "has_national_header",
        "national_header",
        "has_national_motto",
        "national_motto",
    ] {
        assert!(schema["properties"]["document_metadata"]["properties"][field].is_object());
    }
    for field in ["key_value_pairs", "signature_regions", "text_regions"] {
        assert!(schema["properties"]["footer"]["properties"][field].is_object());
    }
    assert_eq!(
        schema["properties"]["footer"]["properties"]["key_value_pairs"]["maxItems"],
        10
    );
    for field in ["page_index", "width", "height"] {
        assert!(
            schema["properties"]["pages"]["items"]["required"]
                .as_array()
                .unwrap()
                .iter()
                .any(|value| value == field)
        );
    }
    for field in ["table_index", "columns", "row_count", "rows"] {
        assert!(
            schema["properties"]["tables"]["items"]["required"]
                .as_array()
                .unwrap()
                .iter()
                .any(|value| value == field)
        );
    }
    for field in ["column_index", "row_span", "col_span", "value", "bbox"] {
        assert!(schema["properties"]["tables"]["items"]["properties"]["rows"]["items"]["properties"]["cells"]["items"]["required"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == field));
    }
    assert!(schema["properties"]["footer"]["properties"]["key_value_pairs"]["items"]["properties"]["key"].is_object());
    assert!(schema["properties"]["footer"]["properties"]["signature_regions"]["items"]["properties"]["text"].is_object());
    assert!(
        schema["properties"]["footer"]["properties"]["text_regions"]["items"]["properties"]["text"]
            .is_object()
    );
}

// Hàm `structured_document_fixture` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_fixture` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn structured_document_fixture() -> serde_json::Value {
    serde_json::json!({
        "document_metadata": {
            "title": {"value": "HÓA ĐƠN GIÁ TRỊ GIA TĂNG", "confidence": 0.99,
                       "bbox": [10, 20, 300, 50]},
            "issued_date": {"value": "2026-12-22", "confidence": 0.95,
                            "bbox": [10, 60, 200, 80]},
            "issuer_name": {"value": "Công ty ABC", "confidence": 0.93,
                            "bbox": [10, 90, 200, 110]},
            "has_national_header": true,
            "national_header": {"value": "CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM", "confidence": 0.98,
                                "bbox": [10, 0, 400, 18]},
            "has_national_motto": true,
            "national_motto": {"value": "Độc lập - Tự do - Hạnh phúc", "confidence": 0.97,
                               "bbox": [100, 20, 320, 38]}
        },
        "pages": [{"page_index": 0, "width": 800, "height": 1100}],
        "tables": [{
            "table_index": 0,
            "page_index": 0,
            "bbox": [20, 120, 780, 700],
            "columns": [
                {"column_index": 0, "name": {"value": "STT", "confidence": 0.99, "bbox": [25, 125, 55, 155]}, "bbox": [20, 120, 60, 700]},
                {"column_index": 1, "name": {"value": "Tên hàng hóa", "confidence": 0.99, "bbox": [65, 125, 200, 155]}, "bbox": [60, 120, 400, 700]},
                {"column_index": 2, "name": {"value": "Thành tiền", "confidence": 0.99, "bbox": [405, 125, 500, 155]}, "bbox": [400, 120, 780, 700]}
            ],
            "row_count": 3,
            "rows": [
                {"row_index": 0, "page_index": 0, "bbox": [20, 120, 780, 160], "cells": [
                    {"column_index": 0, "row_span": 1, "col_span": 1, "value": {"value": "STT", "confidence": 0.99, "bbox": [25, 125, 55, 155]}, "bbox": [20, 120, 60, 160]},
                    {"column_index": 1, "row_span": 1, "col_span": 1, "value": {"value": "Tên hàng hóa", "confidence": 0.99, "bbox": [65, 125, 200, 155]}, "bbox": [60, 120, 400, 160]},
                    {"column_index": 2, "row_span": 1, "col_span": 1, "value": {"value": "Thành tiền", "confidence": 0.99, "bbox": [405, 125, 500, 155]}, "bbox": [400, 120, 780, 160]}
                ]},
                {"row_index": 1, "page_index": 0, "bbox": [20, 160, 780, 200], "cells": [
                    {"column_index": 0, "row_span": 1, "col_span": 1, "value": {"value": "1", "confidence": 0.99, "bbox": [25, 165, 40, 195]}, "bbox": [20, 160, 60, 200]},
                    {"column_index": 1, "row_span": 1, "col_span": 1, "value": {"value": "Bút bi", "confidence": 0.95, "bbox": [65, 165, 120, 195]}, "bbox": [60, 160, 400, 200]},
                    {"column_index": 2, "row_span": 2, "col_span": 1, "value": null, "bbox": [400, 160, 780, 240]}
                ]},
                {"row_index": 2, "page_index": 0, "bbox": [20, 200, 780, 240], "cells": [
                    {"column_index": 0, "row_span": 1, "col_span": 2, "value": {"value": "Ghi chú", "confidence": 0.9, "bbox": [25, 205, 120, 235]}, "bbox": [20, 200, 400, 240]}
                ]}
            ]
        }],
        "footer": {
            "key_value_pairs": [
                {"kind": "key_value", "key": {"value": "Tổng cộng", "confidence": 0.96, "bbox": [400, 750, 500, 770]}, "value": {"value": "100.000", "confidence": 0.91, "bbox": [600, 750, 700, 770]}, "page_index": 0, "bbox": [400, 750, 700, 770]}
            ],
            "signature_regions": [
                {"kind": "signature", "label": null, "text": {"value": "Người mua hàng ký tên", "confidence": 0.9, "bbox": [100, 800, 250, 820]}, "page_index": 0, "bbox": [100, 800, 250, 820]}
            ],
            "text_regions": []
        }
    })
}

// Hàm `structured_document_preserves_table_order_rows_cells_and_footer_values` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_preserves_table_order_rows_cells_and_footer_values` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_preserves_table_order_rows_cells_and_footer_values() {
    let document = structured_document_fixture();
    let result =
        parse_and_finalize_document(document.clone()).expect("validate document structure");

    assert_eq!(result["tables"].as_array().unwrap().len(), 1);
    assert_eq!(result["tables"][0]["row_count"], 3);
    assert_eq!(
        result["tables"][0]["rows"][1]["cells"][2]["value"],
        serde_json::Value::Null
    );
    assert_eq!(result["tables"][0]["rows"][2]["cells"][0]["col_span"], 2);
    assert_eq!(result, document);
    assert_eq!(
        result["footer"]["key_value_pairs"][0]["key"]["value"],
        "Tổng cộng"
    );
    assert_eq!(
        result["footer"]["signature_regions"][0]["text"]["value"],
        "Người mua hàng ký tên"
    );
}

// Hàm `structured_document_rejects_invalid_row_count_and_cell_index` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_invalid_row_count_and_cell_index` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_invalid_row_count_and_cell_index() {
    let mut document = structured_document_fixture();
    document["tables"][0]["rows"][1]["row_index"] = serde_json::json!(0);
    assert!(parse_and_finalize_document(document).is_err());

    let mut document = structured_document_fixture();
    document["tables"][0]["rows"][0]["cells"][0]["column_index"] = serde_json::json!(3);
    assert!(parse_and_finalize_document(document).is_err());
}

// Hàm `structured_document_rejects_invalid_bbox_and_missing_empty_cell` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_invalid_bbox_and_missing_empty_cell` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_invalid_bbox_and_missing_empty_cell() {
    let mut document = structured_document_fixture();
    document["tables"][0]["rows"][0]["cells"][0]["bbox"] = serde_json::json!([1, 2, 3]);
    assert!(parse_and_finalize_document(document).is_err());

    let mut document = structured_document_fixture();
    document["tables"][0]["rows"][1]["cells"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert!(parse_and_finalize_document(document).is_err());
}

// Hàm `structured_document_preserves_national_motto_and_its_bbox` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_preserves_national_motto_and_its_bbox` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_preserves_national_motto_and_its_bbox() {
    let document = structured_document_fixture();
    let expected = document["document_metadata"]["national_motto"].clone();
    let result = parse_and_finalize_document(document).expect("validate national motto");

    assert_eq!(result["document_metadata"]["national_motto"], expected);
    assert_eq!(expected["value"], "Độc lập - Tự do - Hạnh phúc");
    assert_eq!(expected["bbox"], serde_json::json!([100, 20, 320, 38]));
}

// Hàm `structured_document_accepts_absent_national_header_and_motto_as_false_and_null` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_accepts_absent_national_header_and_motto_as_false_and_null` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_accepts_absent_national_header_and_motto_as_false_and_null() {
    let mut document = structured_document_fixture();
    document["document_metadata"]["has_national_header"] = serde_json::json!(false);
    document["document_metadata"]["national_header"] = serde_json::Value::Null;
    document["document_metadata"]["has_national_motto"] = serde_json::json!(false);
    document["document_metadata"]["national_motto"] = serde_json::Value::Null;

    assert_eq!(
        parse_and_finalize_document(document.clone()).expect("document without header or motto"),
        document
    );
}

// Hàm `structured_document_rejects_inconsistent_national_presence_flags` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_inconsistent_national_presence_flags` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_inconsistent_national_presence_flags() {
    for (field, flag) in [
        ("national_header", "has_national_header"),
        ("national_motto", "has_national_motto"),
    ] {
        let mut document = structured_document_fixture();
        document["document_metadata"][flag] = serde_json::json!(false);
        let error = parse_and_finalize_document(document).expect_err("false requires null detail");
        assert!(error.to_string().contains(field), "{field}: {error}");

        let mut document = structured_document_fixture();
        document["document_metadata"][flag] = serde_json::json!(true);
        document["document_metadata"][field] = serde_json::Value::Null;
        let error = parse_and_finalize_document(document).expect_err("true requires detail");
        assert!(error.to_string().contains(field), "{field}: {error}");
    }
}

// Hàm `structured_document_rejects_empty_value_for_present_national_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_empty_value_for_present_national_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_empty_value_for_present_national_text() {
    let mut document = structured_document_fixture();
    document["document_metadata"]["national_motto"]["value"] = serde_json::json!("");
    let error = parse_and_finalize_document(document).expect_err("value is required");
    assert!(error.to_string().contains("national_motto"), "{error}");
}

// Hàm `structured_document_preserves_multiple_pages_and_tables_in_order` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_preserves_multiple_pages_and_tables_in_order` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_preserves_multiple_pages_and_tables_in_order() {
    let mut document = structured_document_fixture();
    document["pages"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "page_index": 1, "width": 800, "height": 1100
        }));
    let mut second_table = document["tables"][0].clone();
    second_table["table_index"] = serde_json::json!(1);
    second_table["page_index"] = serde_json::json!(1);
    for row in second_table["rows"].as_array_mut().unwrap() {
        row["page_index"] = serde_json::json!(1);
    }
    document["tables"]
        .as_array_mut()
        .unwrap()
        .push(second_table);
    document["footer"]["signature_regions"][0]["page_index"] = serde_json::json!(1);

    let result = parse_and_finalize_document(document.clone()).expect("two pages and tables");

    assert_eq!(result, document);
    assert_eq!(result["tables"].as_array().unwrap().len(), 2);
    assert_eq!(
        result["tables"][1]["rows"][1]["cells"][1]["value"]["value"],
        "Bút bi"
    );
}

// Hàm `structured_document_omits_an_entirely_empty_row` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_omits_an_entirely_empty_row` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_omits_an_entirely_empty_row() {
    let mut document = structured_document_fixture();
    document["tables"][0]["row_count"] = serde_json::json!(4);
    document["tables"][0]["rows"].as_array_mut().unwrap().pop();

    let result = parse_and_finalize_document(document).expect("omit blank row");
    assert_eq!(result["tables"][0]["row_count"], 4);
    assert_eq!(result["tables"][0]["rows"].as_array().unwrap().len(), 2);
    assert_eq!(result["tables"][0]["rows"][0]["row_index"], 0);
    assert_eq!(result["tables"][0]["rows"][1]["row_index"], 1);
}

// Hàm `structured_document_accepts_sparse_rows_and_unreadable_content` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_accepts_sparse_rows_and_unreadable_content` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_accepts_sparse_rows_and_unreadable_content() {
    let mut document = structured_document_fixture();
    document["tables"][0]["row_count"] = serde_json::json!(4);
    document["tables"][0]["rows"][1]["cells"][0]["value"] = serde_json::json!({
        "value": null,
        "confidence": 0.49,
        "bbox": [25, 165, 40, 195]
    });
    document["tables"][0]["rows"].as_array_mut().unwrap().pop();

    assert!(parse_and_finalize_document(document).is_ok());
}

// Hàm `structured_document_rejects_unreadable_content_with_high_confidence` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_unreadable_content_with_high_confidence` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_unreadable_content_with_high_confidence() {
    let mut document = structured_document_fixture();
    document["tables"][0]["rows"][1]["cells"][0]["value"] = serde_json::json!({
        "value": null,
        "confidence": 0.5,
        "bbox": [25, 165, 40, 195]
    });

    assert!(parse_and_finalize_document(document).is_err());
}

// Hàm `structured_document_rejects_duplicate_or_out_of_range_sparse_row_indices` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_duplicate_or_out_of_range_sparse_row_indices` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_duplicate_or_out_of_range_sparse_row_indices() {
    for row_index in [0, 4] {
        let mut document = structured_document_fixture();
        document["tables"][0]["row_count"] = serde_json::json!(4);
        document["tables"][0]["rows"][1]["row_index"] = serde_json::json!(row_index);
        assert!(parse_and_finalize_document(document).is_err());
    }
}

// Hàm `structured_document_rejects_missing_required_metadata_and_cell_fields` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_missing_required_metadata_and_cell_fields` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_missing_required_metadata_and_cell_fields() {
    for (pointer, field) in [
        ("/document_metadata", "national_motto"),
        ("/tables/0/columns/0", "name"),
        ("/tables/0/rows/1/cells/2", "value"),
    ] {
        let mut document = structured_document_fixture();
        document
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(field);
        let error = parse_and_finalize_document(document).expect_err("required field must exist");
        assert!(
            error.to_string().contains(field),
            "{pointer}/{field}: {error}"
        );
    }
}

// Hàm `structured_document_rejects_inverted_or_negative_bounding_boxes` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_inverted_or_negative_bounding_boxes` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_inverted_or_negative_bounding_boxes() {
    for bbox in [
        serde_json::json!([60, 120, 20, 160]),
        serde_json::json!([-1, 120, 60, 160]),
        serde_json::json!([20, 160, 60, 120]),
    ] {
        let mut document = structured_document_fixture();
        document["tables"][0]["rows"][0]["cells"][0]["bbox"] = bbox;
        let error = parse_and_finalize_document(document).expect_err("invalid coordinates");
        assert!(error.to_string().contains("bbox"), "{error}");
    }
}

// Hàm `structured_document_rejects_invalid_page_references_and_indices` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_invalid_page_references_and_indices` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_invalid_page_references_and_indices() {
    for pointer in [
        "/pages/0/page_index",
        "/tables/0/table_index",
        "/tables/0/page_index",
        "/tables/0/rows/0/row_index",
        "/tables/0/rows/0/page_index",
        "/footer/signature_regions/0/page_index",
    ] {
        let mut document = structured_document_fixture();
        *document.pointer_mut(pointer).unwrap() = serde_json::json!(10);
        let error = parse_and_finalize_document(document).expect_err("invalid index");
        assert!(error.to_string().contains("index"), "{pointer}: {error}");
    }
}

// Hàm `structured_document_rejects_invalid_confidence_in_metadata_cells_and_footer` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_invalid_confidence_in_metadata_cells_and_footer` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_invalid_confidence_in_metadata_cells_and_footer() {
    for pointer in [
        "/document_metadata/national_motto/confidence",
        "/tables/0/columns/0/name/confidence",
        "/tables/0/rows/0/cells/0/value/confidence",
        "/footer/key_value_pairs/0/value/confidence",
    ] {
        let mut document = structured_document_fixture();
        *document.pointer_mut(pointer).unwrap() = serde_json::json!(1.5);
        let error = parse_and_finalize_document(document).expect_err("invalid confidence");
        assert!(
            error.to_string().contains("confidence"),
            "{pointer}: {error}"
        );
    }
}

// Hàm `structured_document_rejects_merge_overlap_and_out_of_bounds_spans` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_merge_overlap_and_out_of_bounds_spans` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_merge_overlap_and_out_of_bounds_spans() {
    let mut document = structured_document_fixture();
    document["tables"][0]["rows"][2]["cells"][0]["col_span"] = serde_json::json!(3);
    let error = parse_and_finalize_document(document).expect_err("overlapping merged cell");
    assert!(error.to_string().contains("overlaps"), "{error}");

    for (pointer, span) in [
        ("/tables/0/rows/1/cells/2/row_span", serde_json::json!(3)),
        ("/tables/0/rows/0/cells/0/col_span", serde_json::json!(4)),
        ("/tables/0/rows/0/cells/0/row_span", serde_json::json!(0)),
        (
            "/tables/0/rows/0/cells/0/col_span",
            serde_json::json!(u64::MAX),
        ),
        (
            "/tables/0/rows/1/cells/2/row_span",
            serde_json::json!(u64::MAX),
        ),
    ] {
        let mut document = structured_document_fixture();
        *document.pointer_mut(pointer).unwrap() = span;
        assert!(parse_and_finalize_document(document).is_err(), "{pointer}");
    }
}

// Hàm `structured_document_rejects_a_table_without_columns` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `structured_document_rejects_a_table_without_columns` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn structured_document_rejects_a_table_without_columns() {
    let mut document = structured_document_fixture();
    document["tables"][0]["columns"] = serde_json::json!([]);
    for row in document["tables"][0]["rows"].as_array_mut().unwrap() {
        row["cells"] = serde_json::json!([]);
    }
    let error = parse_and_finalize_document(document).expect_err("table needs columns");
    assert!(error.to_string().contains("columns"), "{error}");
}

// Hàm `deepinfra_report_serializes_backend_model_text_and_timing` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `deepinfra_report_serializes_backend_model_text_and_timing` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn deepinfra_report_serializes_backend_model_text_and_timing() {
    let report = DeepInfraReport {
        backend: "deepinfra".into(),
        model: DEFAULT_DEEPINFRA_MODEL.into(),
        text: "Tổng cộng".into(),
        timings_ms: [("request".into(), 125.5)].into_iter().collect(),
    };

    let json = serde_json::to_string(&report).expect("serialize DeepInfra report");

    assert!(json.contains("\"backend\":\"deepinfra\""));
    assert!(json.contains("\"model\":\"Qwen/Qwen3-VL-30B-A3B-Instruct\""));
    assert!(json.contains("\"text\":\"Tổng cộng\""));
    assert!(json.contains("\"request\":125.5"));
}
