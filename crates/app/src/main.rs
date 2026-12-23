//! Điểm vào của binary ứng dụng; khởi tạo logging rồi chuyển quyền cho app shell. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
mod logging;

use bill_ocr::open_app_window;
use gpui_kit::*;

use app_assets::AppAssets;

// Hàm `main` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `main` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn main() {
    if let Err(error) = logging::init() {
        eprintln!("logging initialization failure: {error}");
    }
    application()
        // .with_assets(gpui_kit::assets::Assets)
        .with_assets(AppAssets)
        .run(|cx| {
            init(cx);
            tracing::info!("application started");
            open_app_window(cx).detach_and_log_err(cx);
        });
}
