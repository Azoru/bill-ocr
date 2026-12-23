mod appearance;
mod notify;
mod ocr_settings;
mod settings;
mod settings_store;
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

#[cfg(test)]
mod note_ui_tests;
#[cfg(test)]
mod notify_ui_tests;
#[cfg(test)]
mod ocr_settings_tests;
