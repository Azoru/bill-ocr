use bill_ocr::open_app_window;
use gpui_kit::*;

fn main() {
    application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            init(cx);
            open_app_window(cx).detach_and_log_err(cx);
        });
}
