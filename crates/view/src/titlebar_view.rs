use app_assets::{AppLogo, IconName};
use constants::design_system::{
    AppControlSizeExt, AppIconSizeExt, AppLogoSizeExt, AppRadiusExt, AppSpacingExt,
    AppTypographyExt, app_layout,
};
use gpui_kit::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants, DropdownButton};
use gpui_kit::component::label::Label;
use gpui_kit::component::{ActiveTheme, Icon, TitleBar};

use gpui_kit::actions;

use gpui_kit::*;

use tracing::info;

actions!(my_ui_namespace, [MyAction]);

#[derive(IntoElement)]
pub(crate) struct TitleBarView;

impl RenderOnce for TitleBarView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        info!(
            "Màu muted_foreground hiện đang dùng là: {}",
            cx.theme().muted_foreground
        );
        TitleBar::new()
            .flex_grow_0()
            .flex_shrink_0()
            .h(app_layout::APP_TITLE_BAR_HEIGHT) // Chiều cao tùy chỉnh (mặc định 34px)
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
                    .flex()
                    .items_center()
                    .app_gap_space_2()
                    .child(
                        div()
                            .bg(cx.theme().primary)
                            .app_logo_md()
                            .app_radius_sm()
                            .flex()
                            .justify_center()
                            .items_center()
                            .child(
                                Icon::new(AppLogo::brand())
                                    .text_color(cx.theme().background)
                                    .app_icon_lg(),
                            ),
                    )
                    .child(
                        Breadcrumb::new()
                            .child(
                                BreadcrumbItem::new("Q4 Vendor Invoices")
                                    .app_title_sm()
                                    .text_color(cx.theme().colors.foreground),
                            )
                            .child(
                                BreadcrumbItem::new("INV-2026-0842_northwind.jpg")
                                    .app_label_lg()
                                    .text_color(cx.theme().colors.muted_foreground),
                            ),
                    ),
            )
            // Nội dung bên phải (nằm ngay cạnh cụm nút min/max/close)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("drop-or-upload")
                            .flex_row()
                            .outline()
                            .app_control_md()
                            .border_1()
                            .border_dashed()
                            .border_color(cx.theme().primary)
                            .custom(
                                ButtonCustomVariant::new(cx)
                                    // Trạng thái bình thường: nền button mặc định, chữ & icon rõ nét
                                    .color(cx.theme().button)
                                    .foreground(cx.theme().foreground)
                                    // Khi hover: chuyển sang màu primary
                                    .hover(cx.theme().primary.opacity(0.12)) // Hoặc cx.theme().primary nếu muốn nền đặc
                                    // Khi click giữ (active): đậm hơn một chút
                                    .active(cx.theme().primary.opacity(0.2)),
                            )
                            .icon(
                                Icon::new(IconName::DocumentPlus.outline())
                                    .app_icon_lg()
                                    .text_color(cx.theme().primary),
                            ) // Hoặc Icon tùy chỉnh (FileUp / Upload)
                            .child(Label::new("Drop or Upload").app_title_sm())
                            .on_click(|_, _, _| {
                                // Mở hộp thoại chọn file hoặc xử lý upload
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .mx_2()
                            .items_center()
                            .justify_start()
                            .child(Label::new("Model").app_headline_md())
                            .child(
                                DropdownButton::new("model-choices")
                                    .button(
                                        Button::new("model-choices-btn").child(
                                            Label::new("Medium")
                                                .app_title_sm()
                                                .font_weight(FontWeight::BOLD),
                                        ),
                                    )
                                    .dropdown_menu(|menu, _, _| {
                                        menu.menu("Fast", Box::new(MyAction))
                                            .menu("Medium", Box::new(MyAction))
                                            .menu("Pro", Box::new(MyAction))
                                    }),
                            ),
                    )
                    .child(
                        Button::new("run-ocr-btn")
                            .mr_2()
                            .app_control_md()
                            .cursor_pointer()
                            .custom(
                                ButtonCustomVariant::new(cx)
                                    // Trạng thái bình thường: nền button mặc định, chữ & icon rõ nét
                                    .color(cx.theme().button)
                                    .foreground(cx.theme().foreground)
                                    // Khi hover: chuyển sang màu primary
                                    .hover(cx.theme().primary.opacity(0.12)) // Hoặc cx.theme().primary nếu muốn nền đặc
                                    // Khi click giữ (active): đậm hơn một chút
                                    .active(cx.theme().primary.opacity(0.2)),
                            )
                            .text_color(cx.theme().background)
                            .bg(cx.theme().primary)
                            .icon(Icon::new(IconName::Play.outline()))
                            .label("Run OCR"),
                    ),
            )
    }
}
