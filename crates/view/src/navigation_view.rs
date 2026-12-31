use std::rc::Rc;

use app_assets::IconName;
use constants::app_prelude::{AppControlSizeExt, AppIconSizeExt, AppRadiusExt, AppTypographyExt};
use constants::design_system::{AppThemeColorRole, Typography, app_theme_color};

use crate::screen::AppScreen;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::{ActiveTheme, Icon, h_flex, v_flex};
use gpui_kit::*;

type SidebarToggle = Rc<dyn Fn(&mut Window, &mut App)>;

type ScreenChange = Rc<dyn Fn(AppScreen, &mut App)>;

#[derive(IntoElement)]
pub(crate) struct NavigationView {
    pub(crate) collapsed: bool,
    pub(crate) active_screen: AppScreen,
    pub(crate) on_toggle: SidebarToggle,
    pub(crate) on_screen_change: ScreenChange,
}

impl RenderOnce for NavigationView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let on_toggle = self.on_toggle;
        let on_screen_change = self.on_screen_change;
        let content = if self.collapsed {
            collapsed_sidebar(cx, on_toggle, self.active_screen, on_screen_change)
        } else {
            expanded_sidebar(cx, on_toggle, self.active_screen, on_screen_change)
        };

        v_flex()
            .id("navigation-sidebar")
            .w_full()
            .h_full()
            .min_w_0()
            .flex_shrink_0()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .child(content)
    }
}

fn expanded_sidebar(
    cx: &App,
    on_toggle: SidebarToggle,
    active_screen: AppScreen,
    on_screen_change: ScreenChange,
) -> AnyElement {
    v_flex()
        .w_full()
        .h_full()
        .min_w_0()
        .flex_shrink_0()
        .child(sidebar_header(cx, on_toggle))
        .child(
            Separator::horizontal()
                .w_full()
                .color(cx.theme().sidebar_border),
        )
        .child(sidebar_navigation(cx, active_screen, on_screen_change))
        .child(
            Separator::horizontal()
                .w_full()
                .color(cx.theme().sidebar_border),
        )
        .child(document_queue(cx))
        .child(sidebar_footer(cx))
        .into_any_element()
}

fn collapsed_sidebar(
    cx: &App,
    on_toggle: SidebarToggle,
    active_screen: AppScreen,
    on_screen_change: ScreenChange,
) -> AnyElement {
    v_flex()
        .w_full()
        .h_full()
        .items_center()
        .child(
            h_flex()
                .id("collapsed-sidebar-header")
                .w_full()
                .h(px(49.))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .child(
                    Button::new("expand-sidebar")
                        .ghost()
                        .app_control_icon_box(constants::app_prelude::AppControlSize::Sm)
                        .app_radius_xs()
                        .on_click(move |_, window, cx| on_toggle(window, cx))
                        .icon(
                            Icon::new(IconName::ArrowRightEndOnRectangle.outline()).app_icon_sm(),
                        ),
                ),
        )
        .child(
            v_flex()
                .id("collapsed-sidebar-navigation")
                .w_full()
                .h(px(137.))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .gap_1()
                .child(collapsed_nav_item(
                    "workspace",
                    IconName::Squares2x2,
                    AppScreen::Workspace,
                    active_screen,
                    on_screen_change.clone(),
                    cx,
                ))
                .child(collapsed_nav_item(
                    "history",
                    IconName::Clock,
                    AppScreen::History,
                    active_screen,
                    on_screen_change.clone(),
                    cx,
                ))
                .child(collapsed_nav_item(
                    "settings",
                    IconName::Cog8Tooth,
                    AppScreen::Settings,
                    active_screen,
                    on_screen_change,
                    cx,
                )),
        )
        .into_any_element()
}

fn collapsed_nav_item(
    id: &'static str,
    icon: IconName,
    screen: AppScreen,
    active_screen: AppScreen,
    on_screen_change: ScreenChange,
    cx: &App,
) -> AnyElement {
    let active = screen == active_screen;
    let on_screen_change = on_screen_change.clone();
    Button::new(format!("nav-{id}"))
        .ghost()
        .cursor_pointer()
        .app_control_icon_box(constants::app_prelude::AppControlSize::Lg)
        .app_radius_xs()
        .bg(if active {
            cx.theme().secondary_active
        } else {
            cx.theme().transparent
        })
        .on_click(move |_, _, cx| on_screen_change(screen, cx))
        .icon(Icon::new(icon.outline()).app_icon_lg())
        .text_color(if active {
            cx.theme().primary
        } else {
            cx.theme().sidebar_foreground
        })
        .into_any_element()
}

fn sidebar_header(cx: &App, on_toggle: SidebarToggle) -> impl IntoElement {
    h_flex()
        .id("sidebar-header")
        .w_full()
        .h(px(45.))
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .px(px(12.))
        .child(
            div()
                .app_label_sm()
                .text_color(cx.theme().sidebar_foreground)
                .child("NAVIGATION"),
        )
        .child(
            Button::new("collapse-sidebar")
                .ghost()
                .app_control_xs()
                .app_radius_xs()
                .on_click(move |_, window, cx| {
                    on_toggle(window, cx);
                })
                .child(Icon::new(IconName::ArrowLeftEndOnRectangle.outline()).app_icon_sm()),
        )
}

fn sidebar_navigation(
    cx: &App,
    active_screen: AppScreen,
    on_screen_change: ScreenChange,
) -> impl IntoElement {
    v_flex()
        .id("sidebar-navigation")
        .w_full()
        .h(px(127.))
        .flex_shrink_0()
        .justify_center()
        .gap_1()
        .p(px(8.))
        .child(nav_item(
            "workspace",
            "Workspace",
            IconName::Squares2x2,
            AppScreen::Workspace,
            active_screen,
            on_screen_change.clone(),
            cx,
        ))
        .child(nav_item(
            "history",
            "History",
            IconName::Clock,
            AppScreen::History,
            active_screen,
            on_screen_change.clone(),
            cx,
        ))
        .child(nav_item(
            "settings",
            "Settings",
            IconName::Cog8Tooth,
            AppScreen::Settings,
            active_screen,
            on_screen_change,
            cx,
        ))
}

fn nav_item(
    id: &'static str,
    label: &'static str,
    icon: IconName,
    screen: AppScreen,
    active_screen: AppScreen,
    on_screen_change: ScreenChange,
    cx: &App,
) -> AnyElement {
    let active = screen == active_screen;
    let background = if active {
        cx.theme().secondary_active
    } else {
        cx.theme().sidebar
    };
    let foreground = if active {
        cx.theme().primary
    } else {
        cx.theme().sidebar_foreground
    };

    let on_screen_change = on_screen_change.clone();
    Button::new(format!("nav-{id}"))
        .ghost()
        .flex_grow_0()
        .cursor_pointer()
        .h(px(34.))
        .app_radius_xs()
        .bg(background)
        .text_color(foreground)
        .on_click(move |_, _, cx| on_screen_change(screen, cx))
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .justify_start()
                .size_full()
                .child(
                    Icon::new(icon.outline())
                        .app_icon_lg()
                        .text_color(foreground),
                )
                .child(div().flex_1().title_sm().child(label)),
        )
        .into_any_element()
}

fn document_queue(cx: &App) -> impl IntoElement {
    v_flex()
        .id("document-queue")
        .w_full()
        .flex_1()
        .gap_2()
        .p(px(8.))
        .child(
            h_flex()
                .h(px(20.))
                .items_center()
                .justify_between()
                .px(px(4.))
                .child(
                    div()
                        .app_label_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("Documents"),
                )
                .child(
                    div()
                        .app_mono_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("4"),
                ),
        )
        .child(v_flex().id("document-list").gap_1().children([
            document_row(
                "INV-2026-0842",
                "99.2%",
                "Done",
                IconName::DocumentCheck,
                AppThemeColorRole::StatusSuccessSurface,
                AppThemeColorRole::StatusSuccessForeground,
                cx,
            ),
            document_row(
                "RCPT-1049_supplies",
                "97.8%",
                "Done",
                IconName::DocumentCheck,
                AppThemeColorRole::StatusSuccessSurface,
                AppThemeColorRole::StatusSuccessForeground,
                cx,
            ),
            document_row(
                "PO-7731_freight",
                "Queued",
                "Pending",
                IconName::Clock,
                AppThemeColorRole::StatusWarningSurface,
                AppThemeColorRole::StatusWarningForeground,
                cx,
            ),
            document_row(
                "scan_blurry_09.png",
                "Low DPI",
                "Error",
                IconName::ExclamationCircle,
                AppThemeColorRole::StatusDestructiveSurface,
                AppThemeColorRole::StatusDestructiveForeground,
                cx,
            ),
        ]))
}

fn document_row(
    id: &'static str,
    detail: &'static str,
    status: &'static str,
    icon: IconName,
    status_surface: AppThemeColorRole,
    status_foreground: AppThemeColorRole,
    cx: &App,
) -> impl IntoElement {
    let is_active = id == "INV-2026-0842";
    let row_background = if is_active {
        cx.theme().list_active
    } else {
        cx.theme().sidebar
    };
    let row_foreground = cx.theme().sidebar_foreground;

    div()
        .id(format!("document-{id}"))
        .w_full()
        .h(px(56.))
        .flex()
        .items_center()
        .gap_2()
        .px(px(8.))
        .rounded(px(6.))
        .bg(row_background)
        .border_1()
        .border_color(if is_active {
            cx.theme().list_active_border
        } else {
            cx.theme().transparent
        })
        .child(
            Icon::new(icon.outline())
                .app_icon_sm()
                .text_color(row_foreground),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .app_label_lg()
                        .text_color(row_foreground)
                        .overflow_hidden()
                        .child(id),
                )
                .child(
                    div()
                        .app_mono_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(detail),
                ),
        )
        .child(
            div()
                .app_label_sm()
                .px(px(6.))
                .py(px(2.))
                .app_radius_xs()
                .bg(app_theme_color(cx, status_surface))
                .text_color(app_theme_color(cx, status_foreground))
                .child(status),
        )
}

fn sidebar_footer(cx: &App) -> impl IntoElement {
    h_flex()
        .id("sidebar-footer")
        .w_full()
        .h(px(41.))
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .px(px(12.))
        .border_t_1()
        .border_color(cx.theme().sidebar_border)
        .child(
            div()
                .app_body_sm()
                .text_color(cx.theme().muted_foreground)
                .child("2 of 4 processed"),
        )
        .child(
            div()
                .app_mono_sm()
                .text_color(cx.theme().muted_foreground)
                .child("1.4s avg"),
        )
}
