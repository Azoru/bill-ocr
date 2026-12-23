//! Public boundary của crate và nơi re-export các API mà crate khác được phép dùng. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
mod appearance;
// Module `notify` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
mod notify;
// Module `ocr_settings` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
mod ocr_settings;
// Module `settings` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
mod settings;
// Module `settings_store` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
mod settings_store;
// Module `shell` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
mod shell;

pub use appearance::{AppAppearance, Density, ThemePreference};
pub use notify::{
    OCR_FAIL_MESSAGE, OCR_FAIL_TITLE, OCR_SUCCESS_MESSAGE, OCR_SUCCESS_TITLE, OcrNotifyKind,
    notify_ocr_if_background, push_ocr_notification, window_is_background,
};
pub use shell::{
    AppScreen, AppShell, OCR_IMAGE_PANE_INITIAL, OCR_PREVIEW_PANE_INITIAL, WINDOW_TITLE,
    app_window_options, open_app_window,
};

// Module `note_ui_tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod note_ui_tests;
// Module `notify_ui_tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod notify_ui_tests;
// Module `ocr_settings_tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod ocr_settings_tests;
