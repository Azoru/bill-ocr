use gpui_kit::*;
use gpui_kit::component::{ActiveTheme, Icon, TitleBar};
use gpui_kit::component::button::{Button, ButtonVariants};
use app_assets::IconName;
use constants::design_system::{IconSizeExt, SpacingExt, RadiusExt};

use tracing::info;

#[derive(IntoElement)]
pub(crate) struct TitleBarView;

impl RenderOnce for TitleBarView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // TitleBar::new()
        //     .child(
        //         div()
        //             .gap_gutter_sm()
        //             .flex_row()
        //             .child(
        //
        //             )
        //     )
        TitleBar::new()
            .flex_grow_0()
            .flex_shrink_0()
            .h(px(40.)) // Chiều cao tùy chỉnh (mặc định 34px)
            .bg(cx.theme().background)
            .border_b_1()
            .border_color(cx.theme().border)
            // (Tùy chọn) Chỉ có tác dụng trên Linux nếu muốn tự xử lý trước khi đóng app
            .on_close_window(|_, window, _cx| {
                info!("Đang dọn dẹp dữ liệu trước khi đóng...");
                window.remove_window();
            })
            // Nội dung bên trái (ví dụ: Breadcrumbs / Tên app)
            .child(
                div()
                    // .bg(cx.theme().background)
                    .logo_sm()
                    .app_rounded_sm()
                    .child(Icon::new(IconName::BrandLogo.logo())
                        // .text_color(white())
                        .icon_md()
                    )
            )
            // Nội dung bên phải (nằm ngay cạnh cụm nút min/max/close)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(Button::new("search").icon(Icon::new(IconName::MagnifyingGlass.solid())).ghost())
                    .child(Button::new("settings").icon(Icon::new(IconName::Cog8Tooth.outline())).ghost()),
            )
    }
}