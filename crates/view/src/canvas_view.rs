use app_assets::IconName;
use constants::app_prelude::{AppControlSizeExt, AppIconSizeExt, AppRadiusExt, AppTypographyExt};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::{ActiveTheme, Icon, h_flex, v_flex};
use gpui_kit::*;

#[derive(IntoElement)]
pub(crate) struct CanvasView;

impl RenderOnce for CanvasView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        v_flex()
            .w_full()
            .h_full()
            .min_w_0()
            .flex_shrink_0()
            .bg(cx.theme().background)
            .border_r_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .id("canvas-subheader")
                    .w_full()
                    .h(px(40.))
                    .flex_shrink_0()
                    .justify_between()
                    .items_center()
                    .px(px(16.))
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .app_body_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Document Preview"),
                            )
                            .child(
                                div()
                                    .app_body_md()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("·"),
                            )
                            .child(
                                div()
                                    .app_mono_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("1240 × 1654 px · 300 DPI"),
                            ),
                    )
                    .child(
                        Button::new("bounding-box-count")
                            .ghost()
                            .app_control_xs()
                            .child("7 Bounding Boxes"),
                    ),
            )
            .child(
                div()
                    .id("document-canvas-viewport")
                    .relative()
                    .flex_1()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(24.))
                    .bg(cx.theme().background)
                    .child(invoice_preview(cx))
                    .child(canvas_toolbar(cx)),
            )
    }
}

fn invoice_preview(cx: &App) -> impl IntoElement {
    div()
        .id("invoice-preview")
        .relative()
        .w(px(490.))
        .h(px(656.))
        .flex_shrink_0()
        .p(px(28.))
        .bg(cx.theme().popover)
        .border_1()
        .border_color(cx.theme().border)
        .app_radius_sm()
        .child(
            v_flex()
                .w_full()
                .gap_3()
                .text_color(cx.theme().popover_foreground)
                .child(
                    h_flex()
                        .justify_between()
                        .items_start()
                        .child(
                            v_flex()
                                .gap_1()
                                .child(div().app_title_sm().child("NORTHWIND LOGISTICS"))
                                .child(div().app_body_sm().child("INVOICE")),
                        )
                        .child(
                            div()
                                .app_mono_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("INV-2026-0842"),
                        ),
                )
                .child(div().h(px(1.)).w_full().bg(cx.theme().border))
                .child(
                    h_flex()
                        .gap_8()
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .app_label_sm()
                                        .text_color(cx.theme().muted_foreground)
                                        .child("BILL TO"),
                                )
                                .child(div().app_body_sm().child("Apex Enterprises"))
                                .child(div().app_body_sm().child("123 Industrial Parkway"))
                                .child(div().app_body_sm().child("Seattle, WA 98101")),
                        )
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    div()
                                        .app_label_sm()
                                        .text_color(cx.theme().muted_foreground)
                                        .child("FROM"),
                                )
                                .child(div().app_body_sm().child("Northwind Logistics"))
                                .child(div().app_body_sm().child("456 Freight Way"))
                                .child(div().app_body_sm().child("Chicago, IL 60601")),
                        ),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .mt_2()
                        .child(
                            div()
                                .app_label_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("LINE ITEMS"),
                        )
                        .child(invoice_line("Freight Shipping", "$1,200.00", cx))
                        .child(invoice_line("Fuel Surcharge", "$180.00", cx))
                        .child(invoice_line("Handling Fees", "$90.00", cx)),
                )
                .child(div().h(px(1.)).w_full().bg(cx.theme().border))
                .child(
                    v_flex()
                        .items_end()
                        .gap_1()
                        .child(div().app_mono_sm().child("Subtotal:  $1,470.00"))
                        .child(div().app_mono_sm().child("Tax (8.5%): $124.95"))
                        .child(
                            div()
                                .app_mono_sm()
                                .font_weight(FontWeight::BOLD)
                                .child("Total Due: $1,594.95"),
                        ),
                )
                .child(
                    div()
                        .app_body_sm()
                        .mt_4()
                        .text_color(cx.theme().muted_foreground)
                        .child("Payment Terms: Net 30"),
                ),
        )
        .child(
            div()
                .absolute()
                .top(px(126.))
                .left(px(98.))
                .w(px(180.))
                .h(px(42.))
                .border_1()
                .border_color(cx.theme().primary.opacity(0.7)),
        )
}

fn invoice_line(label: &'static str, amount: &'static str, cx: &App) -> impl IntoElement {
    h_flex()
        .w_full()
        .justify_between()
        .child(div().app_body_sm().child(label))
        .child(
            div()
                .app_mono_sm()
                .text_color(cx.theme().muted_foreground)
                .child(amount),
        )
}

fn canvas_toolbar(cx: &App) -> impl IntoElement {
    h_flex()
        .id("canvas-toolbar")
        .absolute()
        .flex_1()
        .bottom(px(56.))
        .w(px(295.))
        .h(px(42.))
        .items_center()
        .justify_between()
        .gap_1()
        .px(px(8.))
        .bg(cx.theme().popover)
        .border_1()
        .border_color(cx.theme().border)
        .rounded(cx.theme().radius)
        .app_radius_sm()
        .children([
            canvas_icon_button("zoom-out", IconName::Minus, cx),
            div()
                .w(px(48.))
                .text_center()
                .app_mono_sm()
                .child("100%")
                .into_any_element(),
            canvas_icon_button("zoom-in", IconName::Plus, cx),
            // div().w(px(9.)).child(" ").into_any_element(),
            Separator::vertical()
                .py_1()
                .color(cx.theme().muted_foreground)
                .into_any_element(),
            canvas_icon_button("pan-canvas", IconName::HandRaised, cx),
            canvas_icon_button("rotate-left", IconName::ArrowUturnLeft, cx),
            canvas_icon_button("rotate-right", IconName::ArrowUturnRight, cx),
            canvas_icon_button("reset-view", IconName::ArrowPath, cx),
        ])
}

fn canvas_icon_button(id: &'static str, icon: IconName, cx: &App) -> AnyElement {
    Button::new(id)
        // .ghost()
        .app_control_icon_box(constants::app_prelude::AppControlSize::Lg)
        .cursor_pointer()
        .icon(
            Icon::new(icon.outline())
                .app_icon_lg()
                .text_color(cx.theme().muted_foreground),
        )
        .into_any_element()
}
