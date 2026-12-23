//! Các helper tạo notification OCR khi cửa sổ ở nền hoặc đang được sử dụng. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::Notification;
use gpui_kit::{App, Window};

/// Vietnamese copy for OCR mock success (J2 / design §7).
pub const OCR_SUCCESS_TITLE: &str = "OCR thành công";
/// Hằng `OCR_SUCCESS_MESSAGE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `OCR_SUCCESS_MESSAGE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const OCR_SUCCESS_MESSAGE: &str = "Đã nhận dạng hóa đơn.";
/// Vietnamese copy for OCR mock failure.
pub const OCR_FAIL_TITLE: &str = "OCR thất bại";
/// Hằng `OCR_FAIL_MESSAGE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `OCR_FAIL_MESSAGE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const OCR_FAIL_MESSAGE: &str = "Không nhận dạng được hóa đơn.";

/// Enum `OcrNotifyKind` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `OcrNotifyKind` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrNotifyKind {
    Success,
    Failed,
}

/// Hàm `ocr_notification` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `ocr_notification` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn ocr_notification(kind: OcrNotifyKind) -> Notification {
    match kind {
        OcrNotifyKind::Success => {
            Notification::success(OCR_SUCCESS_MESSAGE).title(OCR_SUCCESS_TITLE)
        }
        OcrNotifyKind::Failed => Notification::error(OCR_FAIL_MESSAGE).title(OCR_FAIL_TITLE),
    }
}

/// Hàm `window_is_background` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `window_is_background` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
