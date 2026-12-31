use app_assets::IconName;
use constants::app_prelude::{AppControlSizeExt, AppIconSizeExt, AppRadiusExt, AppTypographyExt};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Icon, h_flex, v_flex};
use gpui_kit::*;

#[derive(IntoElement)]
pub(crate) struct OutputView;

impl RenderOnce for OutputView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        v_flex()
            .id("output-panel")
            .w_full()
            .h_full()
            .min_w_0()
            .flex_shrink_0()
            .bg(cx.theme().background)
            .border_l_1()
            .border_color(cx.theme().border)
            .child(output_header(cx))
            .child(output_body(cx))
            .child(output_footer(cx))
    }
}

fn output_header(cx: &App) -> impl IntoElement {
    v_flex()
        .id("output-header")
        .w_full()
        .h(px(93.))
        .flex_shrink_0()
        .gap_3()
        .p(px(12.))
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            h_flex()
                .h(px(22.))
                .items_center()
                .justify_between()
                .child(div().app_headline_md().child("Extracted Output"))
                .child(
                    div()
                        .app_mono_sm()
                        .px(px(8.))
                        .py(px(2.))
                        .app_radius_xs()
                        .bg(cx.theme().success)
                        .text_color(cx.theme().success_foreground)
                        .child("99.2% confidence"),
                ),
        )
        .child(output_tabs(cx))
}

fn output_tabs(cx: &App) -> impl IntoElement {
    h_flex()
        .id("output-format-tabs")
        .w_full()
        .h(px(34.))
        .gap_1()
        .p(px(4.))
        .rounded(px(6.))
        .bg(cx.theme().tab_bar_segmented)
        .children([
            output_tab("plain-text-tab", "Plain Text", true, cx),
            output_tab("structured-json-tab", "Structured JSON", false, cx),
            output_tab("form-fields-tab", "Form Fields", false, cx),
        ])
}

fn output_tab(id: &'static str, label: &'static str, active: bool, cx: &App) -> AnyElement {
    let background = if active {
        cx.theme().tab_active
    } else {
        cx.theme().transparent
    };
    let foreground = if active {
        cx.theme().tab_active_foreground
    } else {
        cx.theme().tab_foreground
    };

    Button::new(id)
        .ghost()
        .flex_1()
        .h(px(24.))
        .justify_center()
        .app_radius_xs()
        .bg(background)
        .text_color(foreground)
        .child(label)
        .into_any_element()
}

fn output_body(cx: &App) -> impl IntoElement {
    v_flex()
        .id("output-body")
        .w_full()
        .flex_1()
        .min_h_0()
        .p(px(12.))
        .child(
            div()
                .id("plain-text-output")
                .w_full()
                .h_full()
                .min_h_0()
                .p(px(12.))
                .app_mono_sm()
                .text_color(cx.theme().foreground)
                .bg(cx.theme().popover)
                .border_1()
                .border_color(cx.theme().border)
                .app_radius_xs()
                .child(
                    v_flex()
                        .gap_3()
                        .child("NORTHWIND LOGISTICS")
                        .child("INVOICE")
                        .child("Invoice Number: INV-2026-0842")
                        .child("Date: October 24, 2026")
                        .child(div().h(px(1.)).w_full().bg(cx.theme().border))
                        .child(
                            "BILL TO\nApex Enterprises\n123 Industrial Parkway\nSeattle, WA 98101",
                        )
                        .child("FROM\nNorthwind Logistics\n456 Freight Way\nChicago, IL 60601")
                        .child(div().h(px(1.)).w_full().bg(cx.theme().border))
                        .child("LINE ITEMS")
                        .child("- Freight Shipping (Standard) | Qty: 1 | $1,200.00")
                        .child("- Fuel Surcharge              | Qty: 1 | $180.00")
                        .child("- Handling Fees               | Qty: 2 | $45.00")
                        .child("Subtotal:  $1,470.00\nTax (8.5%): $124.95\nTotal Due: $1,594.95")
                        .child("Payment Terms: Net 30"),
                ),
        )
}

fn output_footer(cx: &App) -> impl IntoElement {
    h_flex()
        .id("output-footer")
        .w_full()
        .h(px(61.))
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .px(px(12.))
        .border_t_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .app_body_sm()
                .text_color(cx.theme().muted_foreground)
                .child("Ready to copy or export"),
        )
        .child(
            h_flex()
                .gap_2()
                .child(
                    Button::new("copy-output")
                        .outline()
                        .app_control_lg()
                        .icon(Icon::new(IconName::Clipboard.outline()).app_icon_sm())
                        .label("Copy"),
                )
                .child(
                    Button::new("export-output")
                        .primary()
                        .app_control_lg()
                        .icon(Icon::new(IconName::ArrowDownTray.outline()).app_icon_sm())
                        .label("Export"),
                ),
        )
}
