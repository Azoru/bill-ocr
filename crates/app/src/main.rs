#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui_kit::component::TitleBar;
use gpui_kit::*;
use std::process::exit;
use view::AppView;

use app_assets::AppAssets;
use tracing::{error, info};

use constants::design_system::app_layout::{APP_DEFAULT_WINDOW_HEIGHT, APP_DEFAULT_WINDOW_WIDTH};
use settings::AppSettings;

mod logging;

fn main() {
    if let Err(error) = logging::init() {
        panic!("Khởi động module logging thất bại: {:?}", error);
    }

    application().with_assets(AppAssets).run(|cx| {
        // 1. load fonts vào hệ thống
        if let Err(error) = AppAssets::load_fonts(cx) {
            error!("Không thể load font cho ứng dụng: {}", error);
            exit(-1);
        }

        // 2. Khởi tạo ứng dụng
        init(cx);
        info!("Khởi động ứng dụng ...");

        // 3. Load & apply theme từ AppAssets
        let settings = match AppSettings::new(cx) {
            Ok(settings) => settings,
            Err(error) => {
                error!("Không thể load theme cho ứng dụng: {error}");
                exit(-1);
            }
        };
        cx.set_global(settings);

        let bounds = Bounds::centered(
            None,
            size(APP_DEFAULT_WINDOW_WIDTH, APP_DEFAULT_WINDOW_HEIGHT),
            cx,
        );
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..TitleBar::window_options()
        };
        open_window(options, cx, |window, cx| {
            cx.new(|cx| AppView::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}
