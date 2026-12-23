//! Các kiểu dữ liệu biểu diễn document, page, table, cell, footer và giá trị OCR. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use serde::{Deserialize, Serialize};

/// Kiểu `OcrDocument` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrDocument` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrDocument {
    pub document_metadata: DocumentMetadata,
    pub pages: Vec<OcrPage>,
    pub tables: Vec<OcrTable>,
    pub footer: OcrFooter,
}

/// Kiểu `OcrValue` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrValue` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrValue {
    pub value: Option<String>,
    pub confidence: f64,
    pub bbox: [f64; 4],
}

/// Kiểu `DocumentMetadata` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `DocumentMetadata` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

/// Kiểu `OcrPage` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrPage` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrPage {
    pub page_index: usize,
    pub width: f64,
    pub height: f64,
}

/// Kiểu `OcrTable` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrTable` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrTable {
    pub table_index: usize,
    pub page_index: usize,
    pub bbox: [f64; 4],
    pub columns: Vec<OcrColumn>,
    pub row_count: usize,
    pub rows: Vec<OcrRow>,
}

/// Kiểu `OcrColumn` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrColumn` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrColumn {
    pub column_index: usize,
    pub name: Option<OcrValue>,
    pub bbox: [f64; 4],
}

/// Kiểu `OcrRow` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrRow` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrRow {
    pub row_index: usize,
    pub page_index: usize,
    pub bbox: [f64; 4],
    pub cells: Vec<OcrCell>,
}

/// Kiểu `OcrCell` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrCell` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrCell {
    pub column_index: usize,
    pub row_span: usize,
    pub col_span: usize,
    pub value: Option<OcrValue>,
    pub bbox: [f64; 4],
}

/// Kiểu `OcrFooter` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrFooter` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrFooter {
    pub key_value_pairs: Vec<OcrKeyValuePair>,
    pub signature_regions: Vec<OcrSignatureRegion>,
    pub text_regions: Vec<OcrTextRegion>,
}

/// Kiểu `OcrKeyValuePair` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrKeyValuePair` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrKeyValuePair {
    pub kind: String,
    pub key: OcrValue,
    pub value: OcrValue,
    pub page_index: usize,
    pub bbox: [f64; 4],
}

/// Kiểu `OcrSignatureRegion` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrSignatureRegion` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrSignatureRegion {
    pub kind: String,
    pub label: Option<OcrValue>,
    pub text: Option<OcrValue>,
    pub page_index: usize,
    pub bbox: [f64; 4],
}

/// Kiểu `OcrTextRegion` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrTextRegion` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrTextRegion {
    pub kind: String,
    pub text: OcrValue,
    pub page_index: usize,
    pub bbox: [f64; 4],
}

// Khối `impl` liên kết hành vi của `OcrDocument` với các trait hoặc method được khai báo bên trong.
impl OcrDocument {
    /// Hàm `tables` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `tables` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn tables(&self) -> &[OcrTable] {
        &self.tables
    }
}

// Khối `impl` liên kết hành vi của `OcrTable` với các trait hoặc method được khai báo bên trong.
impl OcrTable {
    /// Hàm `row_count` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `row_count` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn row_count(&self) -> usize {
        self.row_count
    }
    /// Hàm `rows` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `rows` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn rows(&self) -> &[OcrRow] {
        &self.rows
    }
}

// Khối `impl` liên kết hành vi của `OcrRow` với các trait hoặc method được khai báo bên trong.
impl OcrRow {
    /// Hàm `row_index` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `row_index` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn row_index(&self) -> usize {
        self.row_index
    }
    /// Hàm `cells` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `cells` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn cells(&self) -> &[OcrCell] {
        &self.cells
    }
}

// Khối `impl` liên kết hành vi của `OcrCell` với các trait hoặc method được khai báo bên trong.
impl OcrCell {
    /// Hàm `value` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `value` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn value(&self) -> Option<&OcrValue> {
        self.value.as_ref()
    }
    /// Hàm `row_span` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `row_span` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn row_span(&self) -> usize {
        self.row_span
    }
    /// Hàm `col_span` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `col_span` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn col_span(&self) -> usize {
        self.col_span
    }
}

// Khối `impl` liên kết hành vi của `OcrValue` với các trait hoặc method được khai báo bên trong.
impl OcrValue {
    /// Hàm `value` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `value` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }
}
