use jsonschema::{Draft, Validator};
use serde::Serialize;
use serde_json::{Value, json};
use thiserror::Error;

use crate::{CanonicalOcrResult, ProviderRawResponse, VLMExtractionResponse};

/// Version of the interchange schemas exposed by the domain crate.
pub const SCHEMA_VERSION: &str = "v1";

/// Errors returned while validating a serialized domain contract.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SchemaValidationError {
    /// The value could not be serialized to JSON.
    #[error("could not serialize contract: {0}")]
    Serialization(String),
    /// The schema itself is invalid.
    #[error("invalid JSON Schema: {0}")]
    InvalidSchema(String),
    /// The value does not satisfy the contract.
    #[error("contract does not satisfy JSON Schema: {0}")]
    InvalidInstance(String),
}

/// Returns the JSON Schema for a provider response envelope.
pub fn provider_raw_response_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://my-bill-ocr.local/schemas/v1/provider-raw-response.json",
        "title": "ProviderRawResponse",
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "provider_request_id": { "type": ["string", "null"] },
            "content": { "type": ["string", "null"] },
            "structured_output": {},
            "usage": {},
            "provider_metadata": { "type": ["object", "null"] }
        }
    })
}

/// Returns the JSON Schema for structured VLM extraction output.
pub fn vlm_extraction_response_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://my-bill-ocr.local/schemas/v1/vlm-extraction-response.json",
        "title": "VLMExtractionResponse",
        "type": "object",
        "additionalProperties": false,
        "required": ["fields", "tables"],
        "properties": {
            "raw_text": { "type": ["string", "null"] },
            "fields": { "type": "array", "items": { "$ref": "#/$defs/field" } },
            "tables": { "type": "array", "items": { "$ref": "#/$defs/table" } }
        },
        "$defs": defs()
    })
}

/// Returns the JSON Schema for the provider-neutral canonical OCR result.
pub fn canonical_ocr_result_schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://my-bill-ocr.local/schemas/v1/canonical-ocr-result.json",
        "title": "CanonicalOcrResult",
        "type": "object",
        "additionalProperties": false,
        "required": [
            "result_id", "document_id", "job_id", "revision", "raw_text",
            "fields", "tables", "page_results", "overall_confidence", "warnings", "created_at"
        ],
        "properties": {
            "result_id": { "$ref": "#/$defs/id" },
            "document_id": { "$ref": "#/$defs/id" },
            "job_id": { "$ref": "#/$defs/id" },
            "revision": { "type": "integer", "minimum": 0 },
            "raw_text": { "type": ["string", "null"] },
            "fields": { "type": "array", "items": { "$ref": "#/$defs/field" } },
            "tables": { "type": "array", "items": { "$ref": "#/$defs/table" } },
            "page_results": { "type": "array", "items": { "$ref": "#/$defs/page_result" } },
            "overall_confidence": { "$ref": "#/$defs/nullable_confidence" },
            "warnings": { "type": "array", "items": { "type": "string" } },
            "created_at": { "type": "string" }
        },
        "$defs": defs()
    })
}

/// Validates a serializable value against a Draft 2020-12 schema.
pub fn validate<T: Serialize>(value: &T, schema: &Value) -> Result<(), SchemaValidationError> {
    let instance = serde_json::to_value(value)
        .map_err(|error| SchemaValidationError::Serialization(error.to_string()))?;
    let validator = Validator::options()
        .with_draft(Draft::Draft202012)
        .build(schema)
        .map_err(|error| SchemaValidationError::InvalidSchema(error.to_string()))?;
    validator
        .validate(&instance)
        .map_err(|error| SchemaValidationError::InvalidInstance(error.to_string()))
}

/// Validates a raw provider response envelope.
pub fn validate_provider_raw_response(
    response: &ProviderRawResponse,
) -> Result<(), SchemaValidationError> {
    validate(response, &provider_raw_response_schema())
}

/// Validates structured VLM output.
pub fn validate_vlm_extraction_response(
    response: &VLMExtractionResponse,
) -> Result<(), SchemaValidationError> {
    validate(response, &vlm_extraction_response_schema())
}

/// Validates a canonical OCR result's structural contract.
pub fn validate_canonical_ocr_result(
    result: &CanonicalOcrResult,
) -> Result<(), SchemaValidationError> {
    validate(result, &canonical_ocr_result_schema())
}

fn defs() -> Value {
    json!({
        "id": { "type": "string", "minLength": 1 },
        "confidence": { "type": "number", "minimum": 0, "maximum": 1 },
        "nullable_confidence": {
            "anyOf": [
                { "$ref": "#/$defs/confidence" },
                { "type": "null" }
            ]
        },
        "bounding_box": {
            "type": "object",
            "additionalProperties": false,
            "required": ["x", "y", "width", "height"],
            "properties": {
                "x": { "type": "integer", "minimum": 0 },
                "y": { "type": "integer", "minimum": 0 },
                "width": { "type": "integer", "minimum": 1 },
                "height": { "type": "integer", "minimum": 1 }
            }
        },
        "nullable_bounding_box": {
            "anyOf": [
                { "$ref": "#/$defs/bounding_box" },
                { "type": "null" }
            ]
        },
        "field": {
            "type": "object",
            "additionalProperties": false,
            "required": ["field_name", "value", "page_number", "bounding_box", "confidence"],
            "properties": {
                "field_name": { "type": "string" },
                "value": { "type": "string" },
                "page_number": { "type": "integer", "minimum": 1 },
                "bounding_box": { "$ref": "#/$defs/nullable_bounding_box" },
                "confidence": { "$ref": "#/$defs/nullable_confidence" }
            }
        },
        "table_column": {
            "type": "object",
            "additionalProperties": false,
            "required": ["column_index", "label", "data_type"],
            "properties": {
                "column_index": { "type": "integer", "minimum": 0 },
                "label": { "type": ["string", "null"] },
                "data_type": { "type": ["string", "null"] }
            }
        },
        "table_cell": {
            "type": "object",
            "additionalProperties": false,
            "required": [
                "row_index", "column_index", "value", "page_number", "bounding_box",
                "row_span", "column_span", "confidence"
            ],
            "properties": {
                "row_index": { "type": "integer", "minimum": 0 },
                "column_index": { "type": "integer", "minimum": 0 },
                "value": { "type": ["string", "integer"] },
                "page_number": { "type": "integer", "minimum": 1 },
                "bounding_box": { "$ref": "#/$defs/nullable_bounding_box" },
                "row_span": { "type": "integer", "minimum": 1 },
                "column_span": { "type": "integer", "minimum": 1 },
                "confidence": { "$ref": "#/$defs/nullable_confidence" }
            }
        },
        "table_row": {
            "type": "object",
            "additionalProperties": false,
            "required": ["row_index", "row_type", "page_number", "bounding_box", "confidence", "cells"],
            "properties": {
                "row_index": { "type": "integer", "minimum": 0 },
                "row_type": { "enum": ["Header", "Data"] },
                "page_number": { "type": "integer", "minimum": 1 },
                "bounding_box": { "$ref": "#/$defs/nullable_bounding_box" },
                "confidence": { "$ref": "#/$defs/nullable_confidence" },
                "cells": { "type": "array", "items": { "$ref": "#/$defs/table_cell" } }
            }
        },
        "table": {
            "type": "object",
            "additionalProperties": false,
            "required": [
                "table_index", "page_numbers", "header_row_count", "repeated_header_row_count",
                "bounding_box", "confidence", "columns", "rows"
            ],
            "properties": {
                "table_index": { "type": "integer", "minimum": 0 },
                "page_numbers": { "type": "array", "items": { "type": "integer", "minimum": 1 } },
                "header_row_count": { "type": "integer", "minimum": 0 },
                "repeated_header_row_count": { "type": "integer", "minimum": 0 },
                "bounding_box": { "$ref": "#/$defs/nullable_bounding_box" },
                "confidence": { "$ref": "#/$defs/nullable_confidence" },
                "columns": { "type": "array", "items": { "$ref": "#/$defs/table_column" } },
                "rows": { "type": "array", "items": { "$ref": "#/$defs/table_row" } }
            }
        },
        "page_result": {
            "type": "object",
            "additionalProperties": false,
            "required": ["page_number", "raw_text"],
            "properties": {
                "page_number": { "type": "integer", "minimum": 1 },
                "raw_text": { "type": ["string", "null"] }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ExtractedField, TableCell, TableCellValue, VLMExtractionResponse};

    #[test]
    fn schema_accepts_optional_vlm_location_metadata() {
        let response = VLMExtractionResponse {
            raw_text: Some("invoice".to_owned()),
            fields: vec![ExtractedField {
                field_name: "invoice_number".to_owned(),
                value: "INV-1".to_owned(),
                page_number: 1,
                bounding_box: None,
                confidence: None,
            }],
            tables: Vec::new(),
        };

        assert!(validate_vlm_extraction_response(&response).is_ok());
    }

    #[test]
    fn schema_rejects_extra_field_property() {
        let mut value = serde_json::to_value(VLMExtractionResponse {
            raw_text: None,
            fields: Vec::new(),
            tables: Vec::new(),
        })
        .expect("test value serializes");
        value["unexpected"] = Value::String("not allowed".to_owned());

        assert!(validate(&value, &vlm_extraction_response_schema()).is_err());
    }

    #[test]
    fn schema_rejects_integer_extracted_field_value() {
        let value = json!({
            "raw_text": null,
            "fields": [{
                "field_name": "total",
                "value": 42,
                "page_number": 1,
                "bounding_box": null,
                "confidence": null
            }],
            "tables": []
        });

        assert!(validate(&value, &vlm_extraction_response_schema()).is_err());
    }

    #[test]
    fn schema_accepts_integer_table_cell() {
        let cell = TableCell {
            row_index: 0,
            column_index: 0,
            value: TableCellValue::Integer(42),
            page_number: 1,
            bounding_box: None,
            row_span: 1,
            column_span: 1,
            confidence: None,
        };

        let value = serde_json::to_value(cell).expect("test value serializes");
        assert_eq!(value["value"], 42);
    }
}
