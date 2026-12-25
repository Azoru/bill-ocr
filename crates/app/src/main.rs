use gpui_kit::*;
use view::AppView;

use app_assets::AppAssets;
use tracing::{info};

mod logging;

fn main() {
    if let Err(error) = logging::init() {
        panic!("Khởi động module logging thất bại: {:?}", error);
    }

    application()
        .with_assets(AppAssets)
        .run(|cx| {
            init(cx);

            info!("Khởi động ứng dụng ...");
            open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(AppView::new)
            })
            .detach_and_log_err(cx);
        });
}
