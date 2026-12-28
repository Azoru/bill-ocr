use app_assets::IconName;
use constants::app_prelude::{AppControlSizeExt, AppIconSizeExt, AppRadiusExt, AppTypographyExt};
use constants::design_system::IconSizeExt;
use gpui_kit::assets::IconNamed;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::{ActiveTheme, Icon, h_flex, v_flex};
use gpui_kit::*;

#[derive(IntoElement)]
pub(crate) struct NavigationView;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Workspace,
    History,
    Settings,
}

fn nav_item(
    id: &'static str,
    label: &'static str,
    icon: IconName,
    is_active: bool,
    cx: &App,
) -> impl IntoElement {
    let bg_color = if is_active {
        cx.theme().secondary_active
    } else {
        cx.theme().sidebar
    };
    let text_color = if is_active {
        cx.theme().primary
    } else {
        cx.theme().sidebar_foreground
    };

    div()
        .id(id)
        .w_full()
        .flex()
        .items_center()
        .gap_2p5()
        .my_1()
        .px_2p5()
        .py_1p5()
        .rounded(px(6.0))
        .cursor_pointer()
        .bg(bg_color)
        .text_color(text_color)
        .app_title_sm()
        // .when(is_active, |el| el.font_medium())
        .hover(|style| {
            if is_active {
                style.bg(cx.theme().secondary_hover)
            } else {
                style.bg(cx.theme().sidebar_accent.opacity(0.6))
            }
        })
        .child(Icon::new(icon.solid()).app_icon_sm().text_color(text_color))
        .child(label)
        .on_click(|_, _, _| {
            // Chuyển active_tab
        })
}

impl RenderOnce for NavigationView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_tab = NavTab::Workspace;

        v_flex()
            .w(px(300.))
            .h_full()
            .bg(cx.theme().sidebar)
            .flex_shrink_1()
            .flex_grow_0()
            .p_2()
            // Header: NAVIGATION + nút collapse sidebar
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px_2()
                    .child(
                        div()
                            // .text_xs()
                            // .font_semibold()
                            .app_headline_md()
                            .child("NAVIGATION"),
                    )
                    .child(
                        Button::new("collapse-sidebar")
                            .ghost()
                            .cursor_pointer()
                            .app_control_xs()
                            .app_radius_xs()
                            .child(Icon::new(IconName::ArrowLeftEndOnRectangle.outline()).icon_lg()) // Hoặc icon tùy chỉnh
                            .on_click(|_, _, _| {
                                // Xử lý toggle collapse sidebar
                            }),
                    ),
            )
            // vertical divider
            .child(
                Separator::horizontal()
                    .color(cx.theme().sidebar_border)
                    .mx(-px(8.))
                    .my_2(),
            )
            // Các item điều hướng
            .child(nav_item(
                "nav-workspace",
                "Workspace",
                IconName::Squares2x2, // Hoặc Icon tùy chỉnh (document_scanner)
                active_tab == NavTab::Workspace,
                cx,
            ))
            .child(nav_item(
                "nav-history",
                "History",
                IconName::Clock,
                active_tab == NavTab::History,
                cx,
            ))
            .child(nav_item(
                "nav-settings",
                "Settings",
                IconName::Cog8Tooth,
                active_tab == NavTab::Settings,
                cx,
            ))
            // vertical divider
            .child(
                Separator::horizontal()
                    .color(cx.theme().sidebar_border)
                    .mx(-px(8.))
                    .my_2(),
            )
    }
}
