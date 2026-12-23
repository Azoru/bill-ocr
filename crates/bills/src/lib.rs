pub mod attachment_store;
pub mod bill_view;
pub mod commands;
pub mod history;
pub mod model;
pub mod note;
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

#[cfg(test)]
mod history_model_tests;
#[cfg(test)]
mod history_ui_tests;
#[cfg(test)]
mod note_ui_tests;
#[cfg(test)]
mod storage_tests;
