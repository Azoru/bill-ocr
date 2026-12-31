use app_assets::IconName;
use constants::app_prelude::{AppControlSizeExt, AppIconSizeExt, AppRadiusExt, AppTypographyExt};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistoryFilter {
    All,
    Completed,
    Failed,
}

pub(crate) struct HistoryView {
    search: Entity<InputState>,
    filter: HistoryFilter,
    _search_subscription: Subscription,
}

impl HistoryView {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search documents"));
        let search_subscription = cx.subscribe(&search, |view, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
            let _ = view;
        });
        Self {
            search,
            filter: HistoryFilter::All,
            _search_subscription: search_subscription,
        }
    }

    fn set_filter(&mut self, filter: HistoryFilter, cx: &mut Context<Self>) {
        self.filter = filter;
        cx.notify();
    }
}

impl Render for HistoryView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        let search = self.search.clone();
        let active_filter = self.filter;
        let search_value = self.search.read(cx).value();

        v_flex()
            .id("history-screen")
            .size_full()
            .min_h_0()
            .bg(cx.theme().background)
            .child(
                v_flex()
                    .w_full()
                    .flex_shrink_0()
                    .gap_3()
                    .p(px(24.))
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(div().app_headline_lg().child("History"))
                                    .child(
                                        div()
                                            .app_body_sm()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("Review and manage processed documents"),
                                    ),
                            )
                            .child(
                                Button::new("clear-history")
                                    .outline()
                                    .app_control_sm()
                                    .app_radius_xs()
                                    .icon(Icon::new(IconName::Trash.outline()).app_icon_sm())
                                    .label("Clear History"),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .id("history-search-field")
                                    .w(px(320.))
                                    .h(px(36.))
                                    .border_1()
                                    .border_color(cx.theme().border)
                                    .app_radius_xs()
                                    .child(Input::new(&search).id("history-search-input")),
                            )
                            .child(history_filter_button(
                                "history-filter-all",
                                "All documents",
                                HistoryFilter::All,
                                active_filter,
                                view.clone(),
                            ))
                            .child(history_filter_button(
                                "history-filter-completed",
                                "Completed",
                                HistoryFilter::Completed,
                                active_filter,
                                view.clone(),
                            ))
                            .child(history_filter_button(
                                "history-filter-failed",
                                "Failed",
                                HistoryFilter::Failed,
                                active_filter,
                                view,
                            )),
                    ),
            )
            .child(history_table(search_value.as_str(), active_filter, cx))
    }
}

fn history_filter_button(
    id: &'static str,
    label: &'static str,
    filter: HistoryFilter,
    active_filter: HistoryFilter,
    view: WeakEntity<HistoryView>,
) -> impl IntoElement {
    let active = filter == active_filter;
    Button::new(id)
        .when(active, |this| this.primary())
        .when(!active, |this| this.outline())
        .app_control_sm()
        .app_radius_xs()
        .on_click(move |_, _, cx| {
            let _ = view.update(cx, |view, cx| view.set_filter(filter, cx));
        })
        .child(label)
}

fn history_table(query: &str, filter: HistoryFilter, cx: &App) -> impl IntoElement {
    let rows = [
        (
            "INV-2026-0842_northwind.jpg",
            "Today, 10:42 AM",
            "Invoice",
            "99.2%",
            true,
        ),
        (
            "RCPT-1049_supplies.pdf",
            "Yesterday, 4:18 PM",
            "Receipt",
            "97.8%",
            true,
        ),
        (
            "PO-7731_freight.png",
            "Dec 28, 2026",
            "Purchase Order",
            "Queued",
            false,
        ),
        (
            "scan_blurry_09.png",
            "Dec 27, 2026",
            "Document",
            "Low DPI",
            false,
        ),
    ];
    let visible = rows.into_iter().filter(|(name, _, _, status, completed)| {
        history_row_matches(query, filter, name, status, *completed)
    });

    v_flex()
        .id("history-table")
        .flex_1()
        .min_h_0()
        .p(px(24.))
        .gap_2()
        .child(
            h_flex()
                .h(px(40.))
                .px(px(16.))
                .items_center()
                .bg(cx.theme().table_head)
                .text_color(cx.theme().muted_foreground)
                .app_label_sm()
                .children([
                    div().w(px(360.)).child("Document"),
                    div().w(px(180.)).child("Processed"),
                    div().w(px(180.)).child("Type"),
                    div().flex_1().child("Result"),
                ]),
        )
        .children(visible.map(|(name, processed, kind, status, completed)| {
            history_row(name, processed, kind, status, completed, cx)
        }))
        .when(
            query.is_empty() && filter != HistoryFilter::Failed,
            |this| {
                this.child(
                    div()
                        .id("history-empty-placeholder")
                        .w_full()
                        .py(px(24.))
                        .text_center()
                        .text_color(cx.theme().muted_foreground)
                        .app_body_sm()
                        .child("Showing all available documents"),
                )
            },
        )
}

fn history_row_matches(
    query: &str,
    filter: HistoryFilter,
    name: &str,
    status: &str,
    completed: bool,
) -> bool {
    let matches_query = query.is_empty() || name.to_lowercase().contains(&query.to_lowercase());
    let matches_filter = match filter {
        HistoryFilter::All => true,
        HistoryFilter::Completed => completed,
        HistoryFilter::Failed => !completed && status == "Low DPI",
    };
    matches_query && matches_filter
}

fn history_row(
    name: &'static str,
    processed: &'static str,
    kind: &'static str,
    status: &'static str,
    completed: bool,
    cx: &App,
) -> impl IntoElement {
    let status_surface = if completed {
        cx.theme().success
    } else {
        cx.theme().danger
    };
    let status_foreground = if completed {
        cx.theme().success_foreground
    } else {
        cx.theme().danger_foreground
    };

    h_flex()
        .id(format!("history-row-{name}"))
        .w_full()
        .h(px(64.))
        .px(px(16.))
        .items_center()
        .border_b_1()
        .border_color(cx.theme().table_row_border)
        .child(
            h_flex()
                .w(px(360.))
                .items_center()
                .gap_2()
                .child(Icon::new(IconName::DocumentText.outline()).app_icon_md())
                .child(div().app_label_lg().child(name)),
        )
        .child(
            div()
                .w(px(180.))
                .app_body_sm()
                .text_color(cx.theme().muted_foreground)
                .child(processed),
        )
        .child(div().w(px(180.)).app_body_sm().child(kind))
        .child(
            div()
                .app_label_sm()
                .px(px(8.))
                .py(px(4.))
                .app_radius_xs()
                .bg(status_surface)
                .text_color(status_foreground)
                .child(status),
        )
}

#[cfg(test)]
mod tests {
    use super::{HistoryFilter, history_row_matches};

    #[test]
    fn history_filter_matches_query_case_insensitively() {
        assert!(history_row_matches(
            "NORTHWIND",
            HistoryFilter::All,
            "INV-2026-0842_northwind.jpg",
            "99.2%",
            true,
        ));
        assert!(!history_row_matches(
            "missing",
            HistoryFilter::All,
            "INV-2026-0842_northwind.jpg",
            "99.2%",
            true,
        ));
        assert!(history_row_matches(
            "",
            HistoryFilter::All,
            "RCPT-1049_supplies.pdf",
            "97.8%",
            true,
        ));
    }

    #[test]
    fn history_filter_selects_completed_and_low_dpi_failed_rows() {
        assert!(history_row_matches(
            "",
            HistoryFilter::Completed,
            "INV-2026-0842_northwind.jpg",
            "99.2%",
            true,
        ));
        assert!(!history_row_matches(
            "",
            HistoryFilter::Completed,
            "PO-7731_freight.png",
            "Queued",
            false,
        ));
        assert!(history_row_matches(
            "",
            HistoryFilter::Failed,
            "scan_blurry_09.png",
            "Low DPI",
            false,
        ));
        assert!(!history_row_matches(
            "",
            HistoryFilter::Failed,
            "PO-7731_freight.png",
            "Queued",
            false,
        ));
    }
}
