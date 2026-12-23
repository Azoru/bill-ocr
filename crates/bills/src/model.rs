//! State machine của OCR job và kết quả/error gắn với job. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use ocr::{OcrJob, OcrProgress};
use shared::recent_items::RecentItems;

use crate::note::NoteDecorations;

/// Enum `AddBillError` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `AddBillError` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddBillError {
    IdExhausted,
}

/// Kiểu `BillId` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `BillId` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct BillId(u64);

// Khối `impl` liên kết hành vi của `BillId` với các trait hoặc method được khai báo bên trong.
impl BillId {
    /// Hàm `from` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `from` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn from(id: usize) -> Self {
        Self(id as u64)
    }

    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    /// Hàm `raw` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `raw` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn raw(self) -> u64 {
        self.0
    }
}

/// Kiểu `SessionId` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `SessionId` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct SessionId(u64);

// Khối `impl` liên kết hành vi của `SessionId` với các trait hoặc method được khai báo bên trong.
impl SessionId {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    /// Hàm `raw` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `raw` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn raw(self) -> u64 {
        self.0
    }
}

/// Kiểu `Bill` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `Bill` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub struct Bill {
    id: BillId,
    path: Option<String>,
    display_name: Option<String>,
    note: String,
    note_decorations: NoteDecorations,
    ocr: OcrJob,
    ocr_progress: OcrProgress,
}

// Khối `impl` liên kết hành vi của `Bill` với các trait hoặc method được khai báo bên trong.
impl Bill {
    // Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn new(id: BillId) -> Self {
        Self {
            id,
            path: None,
            display_name: None,
            note: String::new(),
            note_decorations: NoteDecorations::default(),
            ocr: OcrJob::default(),
            ocr_progress: OcrProgress::default(),
        }
    }

    /// Hàm `id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn id(&self) -> BillId {
        self.id
    }

    /// Hàm `path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    /// Hàm `display_name` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `display_name` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
    }

    /// Hàm `note` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `note` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn note(&self) -> &str {
        &self.note
    }

    /// Hàm `ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn ocr(&self) -> &OcrJob {
        &self.ocr
    }

    /// Hàm `ocr_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `ocr_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn ocr_mut(&mut self) -> &mut OcrJob {
        &mut self.ocr
    }

    /// Hàm `set_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_path(&mut self, path: impl Into<String>) {
        self.path = Some(path.into());
    }

    /// Hàm `set_display_name` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_display_name` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_display_name(&mut self, name: impl Into<String>) {
        self.display_name = Some(name.into());
    }

    /// Hàm `from_parts` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `from_parts` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn from_parts(
        id: BillId,
        path: Option<String>,
        display_name: Option<String>,
        note: String,
        note_decorations: NoteDecorations,
    ) -> Self {
        Self {
            id,
            path,
            display_name,
            note: crate::note::replace_note(&note),
            note_decorations,
            ocr: OcrJob::default(),
            ocr_progress: OcrProgress::default(),
        }
    }

    /// Hàm `ocr_progress` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `ocr_progress` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn ocr_progress(&self) -> &OcrProgress {
        &self.ocr_progress
    }

    /// Hàm `ocr_progress_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `ocr_progress_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn ocr_progress_mut(&mut self) -> &mut OcrProgress {
        &mut self.ocr_progress
    }

    /// Store note text, refusing characters past 1000 (§4.1).
    pub fn set_note(&mut self, note: impl Into<String>) {
        self.note = crate::note::replace_note(&note.into());
    }

    /// Hàm `note_decorations` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `note_decorations` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn note_decorations(&self) -> &NoteDecorations {
        &self.note_decorations
    }

    /// Hàm `note_decorations_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `note_decorations_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn note_decorations_mut(&mut self) -> &mut NoteDecorations {
        &mut self.note_decorations
    }

    /// Hàm `set_note_decorations` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_note_decorations` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_note_decorations(&mut self, decorations: NoteDecorations) {
        self.note_decorations = decorations;
    }

    /// Hàm `insert_note` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `insert_note` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn insert_note(&mut self, at: usize, chunk: &str) -> bool {
        match crate::note::insert_note(&self.note, at, chunk) {
            Some(next) => {
                self.note = next;
                true
            }
            None => false,
        }
    }
}

/// Kiểu `Session` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `Session` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub struct Session {
    id: SessionId,
    bills: Vec<Bill>,
    next_bill_id: Option<u64>,
    selected_bill_id: Option<BillId>,
}

// Khối `impl` liên kết hành vi của `Session` với các trait hoặc method được khai báo bên trong.
impl Session {
    /// Hàm `from_parts` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `from_parts` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn from_parts(
        id: SessionId,
        next_bill_id: Option<u64>,
        selected_bill_id: Option<BillId>,
    ) -> Self {
        Self {
            id,
            bills: Vec::new(),
            next_bill_id,
            selected_bill_id,
        }
    }

    // Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn new(id: SessionId) -> Self {
        Self {
            id,
            bills: Vec::new(),
            next_bill_id: Some(1),
            selected_bill_id: None,
        }
    }

    /// Hàm `id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn id(&self) -> SessionId {
        self.id
    }

    /// Hàm `bills` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `bills` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn bills(&self) -> &[Bill] {
        &self.bills
    }

    /// Hàm `iter_bills` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `iter_bills` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn iter_bills(&self) -> impl Iterator<Item = &Bill> {
        self.bills.iter()
    }

    /// Hàm `selected_bill_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `selected_bill_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn selected_bill_id(&self) -> Option<BillId> {
        self.selected_bill_id
    }

    /// Hàm `next_bill_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `next_bill_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn next_bill_id(&self) -> Option<u64> {
        self.next_bill_id
    }

    /// Hàm `push_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `push_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn push_bill(&mut self, bill: Bill) {
        self.bills.push(bill);
    }

    /// Hàm `set_selected_bill_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_selected_bill_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_selected_bill_id(&mut self, id: Option<BillId>) {
        self.selected_bill_id = id;
    }

    /// Hàm `add_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `add_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn add_bill(&mut self) -> Result<BillId, AddBillError> {
        let next_id = self.next_bill_id.take().ok_or(AddBillError::IdExhausted)?;
        let id = BillId(next_id);
        self.next_bill_id = next_id.checked_add(1);
        self.bills.push(Bill::new(id));
        Ok(id)
    }

    /// Hàm `bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn bill(&self, id: BillId) -> Option<&Bill> {
        self.bills.iter().find(|b| b.id == id)
    }

    /// Hàm `bill_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `bill_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn bill_mut(&mut self, id: BillId) -> Option<&mut Bill> {
        self.bills.iter_mut().find(|b| b.id == id)
    }

    /// Hàm `remove_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `remove_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn remove_bill(&mut self, id: BillId) -> Option<Bill> {
        let index = self.bills.iter().position(|bill| bill.id == id)?;
        let removed = self.bills.remove(index);
        if self.selected_bill_id == Some(id) {
            self.selected_bill_id = None;
        }
        Some(removed)
    }

    /// Hàm `len` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `len` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn len(&self) -> usize {
        self.bills.len()
    }

    /// Hàm `is_empty` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `is_empty` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn is_empty(&self) -> bool {
        self.bills.is_empty()
    }

    /// Image paths retained by this in-memory OCR session, in insertion order.
    pub fn image_paths(&self) -> impl Iterator<Item = &str> {
        self.bills.iter().filter_map(Bill::path)
    }

    /// Hàm `image_paths_with_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `image_paths_with_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn image_paths_with_id(&self) -> impl Iterator<Item = (BillId, &str)> {
        self.bills
            .iter()
            .filter_map(|b| b.path().map(|p| (b.id(), p)))
    }
}

/// Kiểu `BillWorkspace` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `BillWorkspace` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub struct BillWorkspace {
    next_session_id: u64,
    sessions: Vec<Session>,
    current_session_id: SessionId,
    recent: RecentItems,
}

// Khối `impl` liên kết hành vi của `BillWorkspace` với các trait hoặc method được khai báo bên trong.
impl Default for BillWorkspace {
    // Hàm `default` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `default` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn default() -> Self {
        Self::new()
    }
}

// Khối `impl` liên kết hành vi của `BillWorkspace` với các trait hoặc method được khai báo bên trong.
impl BillWorkspace {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new() -> Self {
        let first = SessionId(1);
        Self {
            next_session_id: 2,
            sessions: vec![Session::new(first)],
            current_session_id: first,
            recent: RecentItems::new(),
        }
    }

    /// Hàm `current_session` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `current_session` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn current_session(&self) -> &Session {
        self.session(self.current_session_id)
            .expect("current session")
    }

    /// Hàm `current_session_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `current_session_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn current_session_mut(&mut self) -> &mut Session {
        let id = self.current_session_id;
        self.session_mut(id).expect("current session")
    }

    /// Hàm `current_session_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `current_session_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn current_session_id(&self) -> SessionId {
        self.current_session_id
    }

    /// Hàm `sessions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `sessions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn sessions(&self) -> &[Session] {
        &self.sessions
    }

    /// Hàm `session` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `session` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn session(&self, id: SessionId) -> Option<&Session> {
        self.sessions.iter().find(|s| s.id == id)
    }

    /// Hàm `session_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `session_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn session_mut(&mut self, id: SessionId) -> Option<&mut Session> {
        self.sessions.iter_mut().find(|s| s.id == id)
    }

    /// Hàm `add_session` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `add_session` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn add_session(&mut self) -> SessionId {
        let id = SessionId(self.next_session_id);
        self.next_session_id += 1;
        self.sessions.push(Session::new(id));
        id
    }

    /// Hàm `next_session_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `next_session_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn next_session_id(&self) -> u64 {
        self.next_session_id
    }

    /// Hàm `replace_sessions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `replace_sessions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn replace_sessions(&mut self, sessions: Vec<Session>) {
        self.sessions = sessions;
    }

    /// Hàm `set_counters` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_counters` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn set_counters(&mut self, next_session_id: u64, current_session_id: SessionId) {
        self.next_session_id = next_session_id;
        self.current_session_id = current_session_id;
    }

    /// Hàm `recent` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `recent` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn recent(&self) -> &RecentItems {
        &self.recent
    }

    /// Hàm `recent_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `recent_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn recent_mut(&mut self) -> &mut RecentItems {
        &mut self.recent
    }
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::*;

    // Hàm `session_holds_multiple_bills` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `session_holds_multiple_bills` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn session_holds_multiple_bills() {
        let mut session = Session::new(SessionId(1));
        let a = session.add_bill().expect("bill ID available");
        let b = session.add_bill().expect("bill ID available");
        assert_ne!(a, b);
        assert_eq!(session.len(), 2);
        assert_eq!(session.bills()[0].id(), a);
        assert_eq!(session.bills()[1].id(), b);
    }

    // Hàm `add_bill_returns_new_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `add_bill_returns_new_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn add_bill_returns_new_id() {
        let mut session = Session::new(SessionId(1));
        assert!(session.is_empty());
        let id = session.add_bill().expect("bill ID available");
        assert_eq!(id.raw(), 1);
        assert_eq!(session.bill(id).map(|b| b.note()), Some(""));
        assert!(session.bill(id).unwrap().path().is_none());
    }

    // Hàm `note_is_attached_to_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `note_is_attached_to_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn note_is_attached_to_bill() {
        let mut session = Session::new(SessionId(1));
        let a = session.add_bill().expect("bill ID available");
        let b = session.add_bill().expect("bill ID available");
        session.bill_mut(a).unwrap().set_note("ghi chú A");
        session.bill_mut(b).unwrap().set_note("ghi chú B");
        assert_eq!(session.bill(a).unwrap().note(), "ghi chú A");
        assert_eq!(session.bill(b).unwrap().note(), "ghi chú B");
    }

    // Hàm `note_cap_on_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `note_cap_on_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn note_cap_on_bill() {
        let mut session = Session::new(SessionId(1));
        let id = session.add_bill().expect("bill ID available");
        let bill = session.bill_mut(id).unwrap();
        bill.set_note("x".repeat(1000));
        assert!(!bill.insert_note(1000, "y"));
        assert_eq!(crate::note::note_char_len(bill.note()), 1000);
    }

    // Hàm `decorations_do_not_change_note_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `decorations_do_not_change_note_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn decorations_do_not_change_note_text() {
        let mut bill = Bill::new(BillId(1));
        bill.set_note("hello");
        bill.note_decorations_mut()
            .toggle_inline(0..5, crate::note::NoteCommand::Bold, false);
        assert_eq!(bill.note(), "hello");
    }

    // Hàm `iterate_bills` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `iterate_bills` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn iterate_bills() {
        let mut session = Session::new(SessionId(1));
        session.add_bill().expect("bill ID available");
        session.add_bill().expect("bill ID available");
        session.add_bill().expect("bill ID available");
        let ids: Vec<u64> = session.iter_bills().map(|b| b.id().raw()).collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }

    // Hàm `image_paths_follow_bill_order` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `image_paths_follow_bill_order` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn image_paths_follow_bill_order() {
        let mut session = Session::new(SessionId(1));
        let first = session.add_bill().expect("bill ID available");
        let second = session.add_bill().expect("bill ID available");
        session.bill_mut(first).unwrap().set_path("first.png");
        session.bill_mut(second).unwrap().set_path("second.jpg");
        assert_eq!(
            session.image_paths().collect::<Vec<_>>(),
            ["first.png", "second.jpg"]
        );
    }

    // Hàm `image_paths_skip_bills_without_images` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `image_paths_skip_bills_without_images` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn image_paths_skip_bills_without_images() {
        let mut session = Session::new(SessionId(1));
        session.add_bill().expect("bill ID available");
        let second = session.add_bill().expect("bill ID available");
        session.bill_mut(second).unwrap().set_path("only.png");
        assert_eq!(session.image_paths().collect::<Vec<_>>(), ["only.png"]);
    }

    // Hàm `remove_bill_removes_first_bill_and_preserves_remaining_order` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `remove_bill_removes_first_bill_and_preserves_remaining_order` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn remove_bill_removes_first_bill_and_preserves_remaining_order() {
        let mut session = Session::new(SessionId(1));
        let first = session.add_bill().expect("bill ID available");
        let middle = session.add_bill().expect("bill ID available");
        let last = session.add_bill().expect("bill ID available");

        let removed_bill = session.remove_bill(first).expect("first bill exists");

        assert_eq!(removed_bill.id(), first);
        assert_eq!(
            session.bills().iter().map(Bill::id).collect::<Vec<_>>(),
            [middle, last]
        );
    }

    // Hàm `remove_bill_removes_middle_bill_and_preserves_remaining_order` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `remove_bill_removes_middle_bill_and_preserves_remaining_order` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn remove_bill_removes_middle_bill_and_preserves_remaining_order() {
        let mut session = Session::new(SessionId(1));
        let first = session.add_bill().expect("bill ID available");
        let middle = session.add_bill().expect("bill ID available");
        let last = session.add_bill().expect("bill ID available");

        session.bill_mut(middle).unwrap().set_path("removed.png");
        let removed_bill = session.remove_bill(middle).expect("middle bill exists");

        assert_eq!(removed_bill.id(), middle);
        assert_eq!(removed_bill.path(), Some("removed.png"));
        assert_eq!(
            session.bills().iter().map(Bill::id).collect::<Vec<_>>(),
            [first, last]
        );
    }

    // Hàm `remove_bill_removes_last_bill_and_preserves_remaining_order` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `remove_bill_removes_last_bill_and_preserves_remaining_order` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn remove_bill_removes_last_bill_and_preserves_remaining_order() {
        let mut session = Session::new(SessionId(1));
        let first = session.add_bill().expect("bill ID available");
        let middle = session.add_bill().expect("bill ID available");
        let last = session.add_bill().expect("bill ID available");

        let removed_bill = session.remove_bill(last).expect("last bill exists");

        assert_eq!(removed_bill.id(), last);
        assert_eq!(
            session.bills().iter().map(Bill::id).collect::<Vec<_>>(),
            [first, middle]
        );
    }

    // Hàm `remove_bill_removes_only_bill_from_single_bill_session` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `remove_bill_removes_only_bill_from_single_bill_session` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn remove_bill_removes_only_bill_from_single_bill_session() {
        let mut session = Session::new(SessionId(1));
        let only = session.add_bill().expect("bill ID available");

        let removed_bill = session.remove_bill(only).expect("only bill exists");

        assert_eq!(removed_bill.id(), only);
        assert!(session.is_empty());
    }

    // Hàm `remove_bill_returns_none_when_same_id_is_removed_twice` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `remove_bill_returns_none_when_same_id_is_removed_twice` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn remove_bill_returns_none_when_same_id_is_removed_twice() {
        let mut session = Session::new(SessionId(1));
        let first = session.add_bill().expect("bill ID available");
        let remaining = session.add_bill().expect("bill ID available");

        assert!(session.remove_bill(first).is_some());
        assert!(session.remove_bill(first).is_none());
        assert_eq!(
            session.bills().iter().map(Bill::id).collect::<Vec<_>>(),
            [remaining]
        );
    }

    // Hàm `remove_bill_returns_none_for_unknown_id_without_mutating_session` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `remove_bill_returns_none_for_unknown_id_without_mutating_session` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn remove_bill_returns_none_for_unknown_id_without_mutating_session() {
        let mut session = Session::new(SessionId(1));
        let existing = session.add_bill().expect("bill ID available");
        let unknown = BillId(999);

        assert!(session.remove_bill(unknown).is_none());
        assert_eq!(
            session.bills().iter().map(Bill::id).collect::<Vec<_>>(),
            [existing]
        );
    }

    // Hàm `removing_selected_bill_clears_selection` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `removing_selected_bill_clears_selection` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn removing_selected_bill_clears_selection() {
        let mut session = Session::new(SessionId(1));
        let selected = session.add_bill().expect("bill ID available");
        let remaining = session.add_bill().expect("bill ID available");
        session.set_selected_bill_id(Some(selected));

        assert!(session.remove_bill(selected).is_some());
        assert_eq!(session.selected_bill_id(), None);
        assert_eq!(
            session.bills().iter().map(Bill::id).collect::<Vec<_>>(),
            [remaining]
        );
    }

    // Hàm `removing_non_selected_bill_preserves_selection` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `removing_non_selected_bill_preserves_selection` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn removing_non_selected_bill_preserves_selection() {
        let mut session = Session::new(SessionId(1));
        let removed = session.add_bill().expect("bill ID available");
        let selected = session.add_bill().expect("bill ID available");
        session.set_selected_bill_id(Some(selected));

        assert!(session.remove_bill(removed).is_some());
        assert_eq!(session.selected_bill_id(), Some(selected));
    }

    // Hàm `open_bill_does_not_add_recent_item_when_bill_id_is_exhausted` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `open_bill_does_not_add_recent_item_when_bill_id_is_exhausted` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn open_bill_does_not_add_recent_item_when_bill_id_is_exhausted() {
        let mut workspace = BillWorkspace::new();
        workspace.current_session_mut().next_bill_id = None;

        assert!(crate::commands::open_bill(&mut workspace, "bill.jpg").is_none());
        assert_eq!(workspace.recent().iter().count(), 0);
        assert!(workspace.current_session().is_empty());
    }

    // Hàm `open_bill_rejects_nonexistent_image_path_without_recent_item` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `open_bill_rejects_nonexistent_image_path_without_recent_item` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn open_bill_rejects_nonexistent_image_path_without_recent_item() {
        let mut workspace = BillWorkspace::new();
        let path = "/definitely/not/a/real/bill-image.jpg";

        assert!(crate::commands::open_bill(&mut workspace, path).is_none());
        assert_eq!(workspace.recent().iter().count(), 0);
        assert!(workspace.current_session().is_empty());
    }

    // Hàm `add_bill_returns_id_exhausted_after_u64_max` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `add_bill_returns_id_exhausted_after_u64_max` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn add_bill_returns_id_exhausted_after_u64_max() {
        let mut session = Session::new(SessionId(1));
        session.next_bill_id = Some(u64::MAX);

        let last_id = session.add_bill().expect("u64::MAX is available");
        assert_eq!(last_id.raw(), u64::MAX);
        assert_eq!(session.len(), 1);

        assert_eq!(session.add_bill(), Err(AddBillError::IdExhausted));
        assert_eq!(session.len(), 1);
        assert!(session.bill(last_id).is_some());
    }

    // Hàm `session_stores_and_loads_selected_bill_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `session_stores_and_loads_selected_bill_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn session_stores_and_loads_selected_bill_id() {
        let mut session = Session::new(SessionId(1));
        let first = session.add_bill().expect("bill ID available");
        let second = session.add_bill().expect("bill ID available");

        assert_eq!(session.selected_bill_id(), None);

        session.set_selected_bill_id(Some(first));
        assert_eq!(session.selected_bill_id(), Some(first));

        session.set_selected_bill_id(Some(second));
        assert_eq!(session.selected_bill_id(), Some(second));
    }

    // Hàm `sessions_keep_selected_bill_ids_isolated` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `sessions_keep_selected_bill_ids_isolated` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn sessions_keep_selected_bill_ids_isolated() {
        let mut workspace = BillWorkspace::new();
        let first_session_id = workspace.current_session_id();
        let first_bill = workspace
            .current_session_mut()
            .add_bill()
            .expect("bill ID available");
        workspace
            .session_mut(first_session_id)
            .expect("first session")
            .set_selected_bill_id(Some(first_bill));

        let second_session_id = workspace.add_session();
        let second_bill = workspace
            .session_mut(second_session_id)
            .expect("second session")
            .add_bill()
            .expect("bill ID available");
        workspace
            .session_mut(second_session_id)
            .expect("second session")
            .set_selected_bill_id(Some(second_bill));

        assert_eq!(
            workspace
                .session(first_session_id)
                .expect("first session")
                .selected_bill_id(),
            Some(first_bill)
        );
        assert_eq!(
            workspace
                .session(second_session_id)
                .expect("second session")
                .selected_bill_id(),
            Some(second_bill)
        );
    }

    // Hàm `new_session_has_no_selected_bill_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new_session_has_no_selected_bill_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn new_session_has_no_selected_bill_id() {
        let mut workspace = BillWorkspace::new();
        let session_id = workspace.add_session();

        assert_eq!(
            workspace
                .session(session_id)
                .expect("new session")
                .selected_bill_id(),
            None
        );
    }

    // Hàm `workspace_history_unit_is_session` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `workspace_history_unit_is_session` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn workspace_history_unit_is_session() {
        let mut workspace = BillWorkspace::new();
        assert_eq!(workspace.sessions().len(), 1);
        workspace
            .current_session_mut()
            .add_bill()
            .expect("bill ID available");
        workspace
            .current_session_mut()
            .add_bill()
            .expect("bill ID available");
        assert_eq!(workspace.current_session().len(), 2);
        let other = workspace.add_session();
        assert_ne!(other, workspace.current_session_id());
        assert_eq!(workspace.sessions().len(), 2);
        assert_eq!(workspace.session(other).unwrap().len(), 0);
    }
}
