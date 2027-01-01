use app_assets::{AppLogo, IconName};
use constants::design_system::{
    AppControlSizeExt, AppIconSizeExt, AppLogoSizeExt, AppRadiusExt, AppTypographyExt, app_layout,
};
use gpui_kit::actions;
use gpui_kit::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use gpui_kit::component::button::{Button, ButtonVariants as _, DropdownButton};
use gpui_kit::component::label::Label;
use gpui_kit::component::separator::Separator;
use gpui_kit::component::{ActiveTheme, Icon, TitleBar, h_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::screen::AppScreen;

actions!(my_ui_namespace, [MyAction]);

#[derive(IntoElement)]
pub(crate) struct TitleBarView {
    pub(crate) screen: AppScreen,
}

impl RenderOnce for TitleBarView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let screen_label = match self.screen {
            AppScreen::Workspace => "Q4 Vendor Invoices",
            AppScreen::History => "History",
            AppScreen::Settings => "Q4 Vendor Invoices",
        };
        let settings_label = self.screen == AppScreen::Settings;
        let show_workspace_tools = self.screen == AppScreen::Workspace;

        TitleBar::new()
            .flex_grow_0()
            .flex_shrink_0()
            .h(app_layout::APP_TITLE_BAR_HEIGHT)
            .bg(cx.theme().title_bar)
            .border_b_1()
            .border_color(cx.theme().title_bar_border)
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .bg(cx.theme().primary)
                            .app_logo_sm()
                            .app_radius_xs()
                            .flex()
                            .justify_center()
                            .items_center()
                            .child(
                                Icon::new(AppLogo::brand())
                                    .app_icon_sm()
                                    .text_color(cx.theme().primary_foreground),
                            ),
                    )
                    .child(
                        Breadcrumb::new()
                            .child(
                                BreadcrumbItem::new(screen_label)
                                    .app_title_sm()
                                    .text_color(cx.theme().foreground),
                            )
                            .when(settings_label, |this| {
                                this.child(
                                    BreadcrumbItem::new("Settings")
                                        .app_title_sm()
                                        .text_color(cx.theme().muted_foreground),
                                )
                            })
                            .when(show_workspace_tools, |this| {
                                this.child(
                                    BreadcrumbItem::new("INV-2026-0842_northwind.jpg")
                                        .app_mono_sm()
                                        .text_color(cx.theme().muted_foreground),
                                )
                            }),
                    ),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .when(show_workspace_tools, |this| {
                        this.child(
                            Button::new("drop-or-upload")
                                .outline()
                                .app_control_sm()
                                .border_1()
                                .border_dashed()
                                .border_color(cx.theme().primary)
                                .icon(Icon::new(IconName::DocumentPlus.outline()).app_icon_sm())
                                .label("Drop or Upload"),
                        )
                    })
                    .when(show_workspace_tools, |this| {
                        this.child(
                            h_flex()
                                .items_center()
                                .gap_2()
                                .child(Label::new("Model").app_title_sm())
                                .child(
                                    DropdownButton::new("model-choices")
                                        .app_control_sm()
                                        .button(
                                            Button::new("model-choices-button")
                                                .outline()
                                                .child("Invoice & Receipt v3.2"),
                                        )
                                        .dropdown_menu(|menu, _, _| {
                                            menu.menu("Fast", Box::new(MyAction))
                                                .menu("Medium", Box::new(MyAction))
                                                .menu("Pro", Box::new(MyAction))
                                        }),
                                ),
                        )
                    })
                    .when(show_workspace_tools, |this| {
                        this.child(
                            Button::new("run-ocr")
                                .primary()
                                .cursor_pointer()
                                .app_control_sm()
                                .app_radius_0()
                                .icon(Icon::new(IconName::Play.outline()).app_icon_sm())
                                .label("Run OCR"),
                        )
                    })
                    .when(cfg!(target_os = "windows"), |this| {
                        this.child(
                            Separator::vertical()
                                .h(px(20.))
                                .w(px(1.))
                                .pr_2()
                                .color(cx.theme().title_bar_border),
                        )
                    }),
            )
    }
}
