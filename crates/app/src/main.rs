use bill_ocr::open_app_window;
use gpui_kit::*;

use app_assets::AppAssets;

fn main() {
    application()
        // .with_assets(gpui_kit::assets::Assets)
        .with_assets(AppAssets)
        .run(|cx| {
            init(cx);
            open_app_window(cx).detach_and_log_err(cx);
        });
}
