use ocr::{DEFAULT_DEEPINFRA_MODEL, SUPPORTED_OCR_MODELS, DeepInfraConfig, DeepInfraError, OcrDocument, parse_document};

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

#[test]
fn default_deepinfra_config_uses_qwen_235b_and_zero_temperature() {
    let config = DeepInfraConfig::new("test-key").expect("valid DeepInfra config");

    assert_eq!(config.model(), DEFAULT_DEEPINFRA_MODEL);
    assert_eq!(config.model(), "Qwen/Qwen3-VL-235B-A22B-Instruct");
    assert!(SUPPORTED_OCR_MODELS.contains(&DEFAULT_DEEPINFRA_MODEL));
    assert_eq!(config.temperature(), 0.0);
}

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

#[test]
fn prompts_require_character_confidence_null_cells_and_compact_json() {
    assert!(ocr::DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("đọc đúng từng ký tự"));
    assert!(ocr::DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("value là null"));
    assert!(ocr::DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("JSON compact"));
}
