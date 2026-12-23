use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrDocument {
    pub document_metadata: DocumentMetadata,
    pub pages: Vec<OcrPage>,
    pub tables: Vec<OcrTable>,
    pub footer: OcrFooter,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrValue {
    pub value: Option<String>,
    pub confidence: f64,
    pub bbox: [f64; 4],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DocumentMetadata {
    pub title: Option<OcrValue>,
    pub issued_date: Option<OcrValue>,
    pub issuer_name: Option<OcrValue>,
    pub has_national_header: bool,
    pub national_header: Option<OcrValue>,
    pub has_national_motto: bool,
    pub national_motto: Option<OcrValue>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrPage {
    pub page_index: usize,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrTable {
    pub table_index: usize,
    pub page_index: usize,
    pub bbox: [f64; 4],
    pub columns: Vec<OcrColumn>,
    pub row_count: usize,
    pub rows: Vec<OcrRow>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrColumn {
    pub column_index: usize,
    pub name: Option<OcrValue>,
    pub bbox: [f64; 4],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrRow {
    pub row_index: usize,
    pub page_index: usize,
    pub bbox: [f64; 4],
    pub cells: Vec<OcrCell>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrCell {
    pub column_index: usize,
    pub row_span: usize,
    pub col_span: usize,
    pub value: Option<OcrValue>,
    pub bbox: [f64; 4],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrFooter {
    pub key_value_pairs: Vec<OcrKeyValuePair>,
    pub signature_regions: Vec<OcrSignatureRegion>,
    pub text_regions: Vec<OcrTextRegion>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrKeyValuePair {
    pub kind: String,
    pub key: OcrValue,
    pub value: OcrValue,
    pub page_index: usize,
    pub bbox: [f64; 4],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrSignatureRegion {
    pub kind: String,
    pub label: Option<OcrValue>,
    pub text: Option<OcrValue>,
    pub page_index: usize,
    pub bbox: [f64; 4],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrTextRegion {
    pub kind: String,
    pub text: OcrValue,
    pub page_index: usize,
    pub bbox: [f64; 4],
}

impl OcrDocument {
    pub fn tables(&self) -> &[OcrTable] {
        &self.tables
    }
}

impl OcrTable {
    pub fn row_count(&self) -> usize {
        self.row_count
    }
    pub fn rows(&self) -> &[OcrRow] {
        &self.rows
    }
}

impl OcrRow {
    pub fn row_index(&self) -> usize {
        self.row_index
    }
    pub fn cells(&self) -> &[OcrCell] {
        &self.cells
    }
}

impl OcrCell {
    pub fn value(&self) -> Option<&OcrValue> {
        self.value.as_ref()
    }
    pub fn row_span(&self) -> usize {
        self.row_span
    }
    pub fn col_span(&self) -> usize {
        self.col_span
    }
}

impl OcrValue {
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }
}
