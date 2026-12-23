//! Public boundary của crate và nơi re-export các API mà crate khác được phép dùng. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
pub mod attachment_store;
/// Module `bill_view` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod bill_view;
/// Module `commands` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod commands;
/// Module `history` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod history;
/// Module `model` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod model;
/// Module `note` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod note;
/// Module `persistence` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod persistence;

pub use attachment_store::AttachmentStore;
pub use bill_view::{BillView, BillViewEvent};
pub use commands::{accepts_image_path, open_bill};
pub use history::{
    HistoryLayout, HistoryView, filter_sessions_by_name, last_committed_ocr_text,
    seed_history_mock, session_display_name,
};
pub use model::{AddBillError, Bill, BillId, BillWorkspace, Session, SessionId};
pub use note::{
    NOTE_MAX_CHARS, NoteCommand, NoteDecorations, StickyStyle, clamp_note, note_char_len,
};
pub use persistence::WorkspaceStore;

// Module `history_model_tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod history_model_tests;
// Module `history_ui_tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod history_ui_tests;
// Module `note_ui_tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod note_ui_tests;
// Module `storage_tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod storage_tests;
