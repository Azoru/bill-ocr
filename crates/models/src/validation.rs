use thiserror::Error;

use crate::{CanonicalOcrResult, Document, Provider};

/// Domain validation failures that require more context than JSON Schema provides.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainValidationError {
    /// A provider has an empty display name.
    #[error("provider {provider_id} name cannot be blank")]
    EmptyProviderName { provider_id: String },
    /// A provider endpoint is not an HTTPS URL.
    #[error("provider {provider_id} base URL must use https")]
    InvalidProviderBaseUrl { provider_id: String },
    /// A model identifier occurs more than once in the registry.
    #[error("model identifier is duplicated: {model_id}")]
    DuplicateModelId { model_id: String },
    /// A model points to a provider other than its registry owner.
    #[error("model {model_id} does not belong to provider {provider_id}")]
    ModelProviderMismatch {
        model_id: String,
        provider_id: String,
    },
    /// A field references a page that is not part of the document.
    #[error("field {field_name} references missing page {page_number}")]
    MissingFieldPage {
        field_name: String,
        page_number: u32,
    },
    /// A table references a page that is not part of the document.
    #[error("table {table_index} references missing page {page_number}")]
    MissingTablePage {
        table_index: u32,
        page_number: u32,
    },
    /// A row or cell references a page that is not part of the document.
    #[error("table {table_index} row {row_index} references missing page {page_number}")]
    MissingRowPage {
        table_index: u32,
        row_index: u32,
        page_number: u32,
    },
    /// A cell has a page different from its owning row.
    #[error("table {table_index} row {row_index} cell page does not match row page")]
    CellPageMismatch { table_index: u32, row_index: u32 },
    /// A table cell exceeds the physical table dimensions.
    #[error(
        "table {table_index} cell at row {row_index}, column {column_index} exceeds table bounds"
    )]
    CellOutsideTable {
        table_index: u32,
        row_index: u32,
        column_index: u32,
    },
    /// A bounding box does not fit within its page coordinate system.
    #[error("{item} bounding box exceeds page {page_number} bounds")]
    BoundingBoxOutsidePage { item: String, page_number: u32 },
}

/// Validates provider and model relationships without accessing credentials.
pub fn validate_provider_registry(providers: &[Provider]) -> Result<(), DomainValidationError> {
    let mut model_ids = std::collections::HashSet::new();

    for provider in providers {
        if provider.name.trim().is_empty() {
            return Err(DomainValidationError::EmptyProviderName {
                provider_id: provider.provider_id.to_string(),
            });
        }
        if !is_https_url(&provider.base_url) {
            return Err(DomainValidationError::InvalidProviderBaseUrl {
                provider_id: provider.provider_id.to_string(),
            });
        }

        for model in &provider.models {
            if model.provider_id != provider.provider_id {
                return Err(DomainValidationError::ModelProviderMismatch {
                    model_id: model.model_id.to_string(),
                    provider_id: provider.provider_id.to_string(),
                });
            }
            if !model_ids.insert(model.model_id.clone()) {
                return Err(DomainValidationError::DuplicateModelId {
                    model_id: model.model_id.to_string(),
                });
            }
        }
    }

    Ok(())
}

/// Validates page references, spans and bounding boxes against the source document.
pub fn validate_result_geometry(
    result: &CanonicalOcrResult,
    document: &Document,
) -> Result<(), DomainValidationError> {
    for field in &result.fields {
        let Some(page) = document
            .pages
            .iter()
            .find(|page| page.page_number == field.page_number)
        else {
            return Err(DomainValidationError::MissingFieldPage {
                field_name: field.field_name.clone(),
                page_number: field.page_number,
            });
        };
        if let Some(bounding_box) = field.bounding_box {
            validate_bounding_box(
                &format!("field {}", field.field_name),
                field.page_number,
                bounding_box,
                page.source_size.width,
                page.source_size.height,
            )?;
        }
    }

    for table in &result.tables {
        for page_number in &table.page_numbers {
            if document
                .pages
                .iter()
                .all(|page| page.page_number != *page_number)
            {
                return Err(DomainValidationError::MissingTablePage {
                    table_index: table.table_index,
                    page_number: *page_number,
                });
            }
        }

        for row in &table.rows {
            let Some(page) = document
                .pages
                .iter()
                .find(|page| page.page_number == row.page_number)
            else {
                return Err(DomainValidationError::MissingRowPage {
                    table_index: table.table_index,
                    row_index: row.row_index,
                    page_number: row.page_number,
                });
            };
            if let Some(bounding_box) = row.bounding_box {
                validate_bounding_box(
                    &format!("table {} row {}", table.table_index, row.row_index),
                    row.page_number,
                    bounding_box,
                    page.source_size.width,
                    page.source_size.height,
                )?;
            }

            for cell in &row.cells {
                if cell.page_number != row.page_number {
                    return Err(DomainValidationError::CellPageMismatch {
                        table_index: table.table_index,
                        row_index: row.row_index,
                    });
                }
                let row_end = cell.row_index.saturating_add(cell.row_span);
                let column_end = cell.column_index.saturating_add(cell.column_span);
                if row_end > table.rows.len() as u32 || column_end > table.columns.len() as u32 {
                    return Err(DomainValidationError::CellOutsideTable {
                        table_index: table.table_index,
                        row_index: cell.row_index,
                        column_index: cell.column_index,
                    });
                }
                if let Some(bounding_box) = cell.bounding_box {
                    validate_bounding_box(
                        &format!(
                            "table {} row {} column {}",
                            table.table_index, cell.row_index, cell.column_index
                        ),
                        cell.page_number,
                        bounding_box,
                        page.source_size.width,
                        page.source_size.height,
                    )?;
                }
            }
        }
    }

    Ok(())
}

fn is_https_url(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed.starts_with("https://")
        && trimmed.len() > "https://".len()
        && !trimmed.chars().any(char::is_whitespace)
}

fn validate_bounding_box(
    item: &str,
    page_number: u32,
    bounding_box: crate::BoundingBox,
    page_width: u32,
    page_height: u32,
) -> Result<(), DomainValidationError> {
    let fits_width = bounding_box
        .x
        .checked_add(bounding_box.width)
        .is_some_and(|end| end <= page_width);
    let fits_height = bounding_box
        .y
        .checked_add(bounding_box.height)
        .is_some_and(|end| end <= page_height);
    if !fits_width || !fits_height {
        return Err(DomainValidationError::BoundingBoxOutsidePage {
            item: item.to_owned(),
            page_number,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;
    use crate::{
        DocumentPage, DocumentSource, FileType, ModelId, OcrCapabilities, OcrModel, PageId,
        PageSize, PreprocessingState, ProviderId, TableCell, TableCellValue, TableColumn,
        TableRow, RowType,
    };

    fn document() -> Document {
        let document_id = crate::DocumentId::new();
        Document {
            document_id,
            source: DocumentSource::Reference {
                value: "fixture".to_owned(),
                available: true,
            },
            original_name: "fixture.pdf".to_owned(),
            file_type: FileType::Pdf,
            file_size: 1,
            page_count: 1,
            created_at: Utc::now(),
            pages: vec![DocumentPage {
                page_id: PageId::new(),
                document_id,
                page_number: 1,
                source_size: PageSize::new(100, 100).expect("valid fixture size"),
                orientation: crate::Orientation::None,
                preview_reference: None,
                preprocessing_state: PreprocessingState::Pending,
            }],
        }
    }

    fn result_with_table(cell: TableCell) -> CanonicalOcrResult {
        CanonicalOcrResult {
            result_id: crate::ResultId::new(),
            document_id: crate::DocumentId::new(),
            job_id: crate::OcrJobId::new(),
            revision: 1,
            raw_text: None,
            fields: Vec::new(),
            tables: vec![crate::ExtractedTable {
                table_index: 0,
                page_numbers: vec![1],
                header_row_count: 0,
                repeated_header_row_count: 0,
                bounding_box: None,
                confidence: None,
                columns: vec![TableColumn {
                    column_index: 0,
                    label: None,
                    data_type: None,
                }],
                rows: vec![TableRow {
                    row_index: 0,
                    row_type: RowType::Data,
                    page_number: 1,
                    bounding_box: None,
                    confidence: None,
                    cells: vec![cell],
                }],
            }],
            page_results: Vec::new(),
            overall_confidence: None,
            warnings: Vec::new(),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn provider_registry_rejects_model_from_another_provider() {
        let provider_id = ProviderId::new("deepinfra").expect("valid fixture id");
        let other_provider = ProviderId::new("other").expect("valid fixture id");
        let model_id = ModelId::new("model").expect("valid fixture id");
        let provider = Provider {
            provider_id: provider_id.clone(),
            name: "DeepInfra".to_owned(),
            base_url: "https://api.deepinfra.com/v1/anthropic".to_owned(),
            models: vec![OcrModel {
                model_id,
                provider_id: other_provider,
                name: "model".to_owned(),
                version: "1".to_owned(),
                capabilities: OcrCapabilities {
                    vision_input: true,
                    structured_output: true,
                    bounding_box: false,
                    confidence: false,
                    context_limit: None,
                },
            }],
        };

        assert!(matches!(
            validate_provider_registry(&[provider]),
            Err(DomainValidationError::ModelProviderMismatch { .. })
        ));
    }

    #[test]
    fn result_geometry_rejects_cell_outside_table() {
        let cell = TableCell {
            row_index: 0,
            column_index: 0,
            value: TableCellValue::Text("value".to_owned()),
            page_number: 1,
            bounding_box: None,
            row_span: 1,
            column_span: 2,
            confidence: None,
        };
        let result = result_with_table(cell);

        assert!(matches!(
            validate_result_geometry(&result, &document()),
            Err(DomainValidationError::CellOutsideTable { .. })
        ));
    }
}
