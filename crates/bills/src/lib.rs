pub mod bill_view;
pub mod commands;
pub mod history;
pub mod model;
pub mod note;
pub mod note_editor;

pub use bill_view::BillView;
pub use commands::{accepts_image_path, open_bill, session_shows_carousel};
pub use history::{
    HistoryLayout, HistoryView, filter_sessions_by_name, last_committed_ocr_text,
    seed_history_mock, session_display_name,
};
pub use model::{Bill, BillId, BillWorkspace, Session, SessionId};
pub use note::{
    NOTE_MAX_CHARS, NoteCommand, NoteDecorations, StickyStyle, clamp_note, note_char_len,
};

#[cfg(test)]
mod history_model_tests;
#[cfg(test)]
mod history_ui_tests;
#[cfg(test)]
mod note_ui_tests;
