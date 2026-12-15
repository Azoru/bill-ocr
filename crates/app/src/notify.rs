use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::Notification;
use gpui_kit::{App, Window};

/// Vietnamese copy for OCR mock success (J2 / design §7).
pub const OCR_SUCCESS_TITLE: &str = "OCR thành công";
pub const OCR_SUCCESS_MESSAGE: &str = "Đã nhận dạng hóa đơn.";
/// Vietnamese copy for OCR mock failure.
pub const OCR_FAIL_TITLE: &str = "OCR thất bại";
pub const OCR_FAIL_MESSAGE: &str = "Không nhận dạng được hóa đơn.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrNotifyKind {
    Success,
    Failed,
}

pub fn ocr_notification(kind: OcrNotifyKind) -> Notification {
    match kind {
        OcrNotifyKind::Success => {
            Notification::success(OCR_SUCCESS_MESSAGE).title(OCR_SUCCESS_TITLE)
        }
        OcrNotifyKind::Failed => Notification::error(OCR_FAIL_MESSAGE).title(OCR_FAIL_TITLE),
    }
}

pub fn window_is_background(window: &Window) -> bool {
    !window.is_window_active()
}

/// Kit Notification through Root. For tests and for the background path.
pub fn push_ocr_notification(window: &mut Window, cx: &mut App, kind: OcrNotifyKind) {
    window.push_notification(ocr_notification(kind), cx);
}

/// J2: error/success while the window is not focused. J1 Alert is not implemented.
pub fn notify_ocr_if_background(window: &mut Window, cx: &mut App, kind: OcrNotifyKind) {
    if window_is_background(window) {
        push_ocr_notification(window, cx, kind);
    }
}
