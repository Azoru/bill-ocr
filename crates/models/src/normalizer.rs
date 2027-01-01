use chrono::Utc;
use thiserror::Error;

use crate::{
    CanonicalOcrResult, DocumentId, OcrJobId, ProviderRawResponse, ResultId, VLMExtractionResponse,
    validate_vlm_extraction_response,
};

/// Errors returned while converting provider output into the canonical OCR contract.
#[derive(Debug, Error)]
pub enum NormalizationError {
    /// Neither structured output nor textual content was returned by the provider.
    #[error("OCR provider response contains no structured output or content")]
    MissingContent,
    /// The provider content is not valid JSON for the extraction contract.
    #[error("OCR provider content is not valid extraction JSON: {0}")]
    InvalidJson(String),
    /// The structured extraction does not satisfy the domain schema.
    #[error("OCR extraction response failed schema validation: {0}")]
    Schema(#[from] crate::SchemaValidationError),
}

/// Normalizes a provider response into a provider-neutral canonical result.
///
/// Structured output takes precedence over textual content. Text content is used as a
/// JSON fallback because compatible chat-completions providers commonly return the
/// structured contract inside the assistant message.
pub fn normalize_provider_response(
    response: &ProviderRawResponse,
    document_id: DocumentId,
    job_id: OcrJobId,
    revision: u64,
) -> Result<CanonicalOcrResult, NormalizationError> {
    let extraction = match response.structured_output.as_ref() {
        Some(value) => serde_json::from_value::<VLMExtractionResponse>(value.clone())
            .map_err(|error| NormalizationError::InvalidJson(error.to_string()))?,
        None => {
            let content = response
                .content
                .as_deref()
                .filter(|content| !content.trim().is_empty())
                .ok_or(NormalizationError::MissingContent)?;
            serde_json::from_str::<VLMExtractionResponse>(content)
                .map_err(|error| NormalizationError::InvalidJson(error.to_string()))?
        }
    };

    validate_vlm_extraction_response(&extraction)?;

    Ok(CanonicalOcrResult {
        result_id: ResultId::new(),
        document_id,
        job_id,
        revision,
        raw_text: extraction.raw_text,
        fields: extraction.fields,
        tables: extraction.tables,
        page_results: Vec::new(),
        overall_confidence: None,
        warnings: Vec::new(),
        created_at: Utc::now(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ExtractedField, TableCell, TableCellValue};

    fn response() -> VLMExtractionResponse {
        VLMExtractionResponse {
            raw_text: Some("Hoá đơn".to_owned()),
            fields: vec![ExtractedField {
                field_name: "invoice_number".to_owned(),
                value: "INV-1".to_owned(),
                page_number: 1,
                bounding_box: None,
                confidence: None,
            }],
            tables: vec![crate::ExtractedTable {
                table_index: 0,
                page_numbers: vec![1],
                header_row_count: 0,
                repeated_header_row_count: 0,
                bounding_box: None,
                confidence: None,
                columns: vec![crate::TableColumn {
                    column_index: 0,
                    label: Some("Amount".to_owned()),
                    data_type: None,
                }],
                rows: vec![crate::TableRow {
                    row_index: 0,
                    row_type: crate::RowType::Data,
                    page_number: 1,
                    bounding_box: None,
                    confidence: None,
                    cells: vec![TableCell {
                        row_index: 0,
                        column_index: 0,
                        value: TableCellValue::Integer(42),
                        page_number: 1,
                        bounding_box: None,
                        row_span: 1,
                        column_span: 1,
                        confidence: None,
                    }],
                }],
            }],
        }
    }

    #[test]
    fn normalizer_prefers_structured_output_and_preserves_values() {
        let response = ProviderRawResponse {
            provider_request_id: Some("request-1".to_owned()),
            content: Some("not used".to_owned()),
            structured_output: Some(serde_json::to_value(response()).expect("fixture serializes")),
            usage: None,
            provider_metadata: None,
        };

        let result = normalize_provider_response(
            &response,
            DocumentId::new(),
            OcrJobId::new(),
            3,
        )
        .expect("structured fixture normalizes");

        assert_eq!(result.raw_text.as_deref(), Some("Hoá đơn"));
        assert_eq!(result.fields[0].value, "INV-1");
        assert_eq!(result.tables[0].rows[0].cells[0].value, TableCellValue::Integer(42));
        assert_eq!(result.revision, 3);
    }

    #[test]
    fn normalizer_uses_json_content_fallback() {
        let content = serde_json::to_string(&response()).expect("fixture serializes");
        let provider_response = ProviderRawResponse {
            provider_request_id: None,
            content: Some(content),
            structured_output: None,
            usage: None,
            provider_metadata: None,
        };

        let result = normalize_provider_response(
            &provider_response,
            DocumentId::new(),
            OcrJobId::new(),
            1,
        )
        .expect("content fixture normalizes");

        assert_eq!(result.fields.len(), 1);
    }

    #[test]
    fn normalizer_rejects_missing_content() {
        let provider_response = ProviderRawResponse {
            provider_request_id: None,
            content: None,
            structured_output: None,
            usage: None,
            provider_metadata: None,
        };

        assert!(matches!(
            normalize_provider_response(
                &provider_response,
                DocumentId::new(),
                OcrJobId::new(),
                1,
            ),
            Err(NormalizationError::MissingContent)
        ));
    }
}
