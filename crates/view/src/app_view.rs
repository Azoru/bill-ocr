use std::rc::Rc;

use constants::design_system::app_layout;
use gpui_kit::component::{ActiveTheme, ResizableState, h_resizable, resizable_panel, v_flex};
use gpui_kit::*;

use crate::{
    canvas_view::CanvasView, history_view::HistoryView, navigation_view::NavigationView,
    output_view::OutputView,
    runtime::ApplicationRuntime,
    screen::AppScreen,
    settings_view::SettingsView,
    titlebar_view::TitleBarView,
};

pub struct AppView {
    resize_state: Entity<ResizableState>,
    sidebar_collapsed: bool,
    last_expanded_sidebar_width: Pixels,
    screen: AppScreen,
    _runtime: ApplicationRuntime,
    history_view: Entity<HistoryView>,
    settings_view: Entity<SettingsView>,
    _resize_subscription: Subscription,
    _appearance_subscription: Subscription,
}

impl AppView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let resize_state = cx.new(|_| ResizableState::default());
        let runtime = match ApplicationRuntime::new(cx) {
            Ok(runtime) => runtime,
            Err(error) => {
                tracing::error!("OCR provider initialization failed; OCR is unavailable: {error}");
                ApplicationRuntime::without_provider(cx)
            }
        };
        let history_store = runtime.history_store.clone();
        let document_store = runtime.document_store.clone();
        let settings_store = runtime.settings_store.clone();
        let history_view = cx.new(|cx| HistoryView::new(window, history_store, document_store, cx));
        let settings_view = cx.new(|cx| SettingsView::new(settings_store, cx));
        let _ = settings::apply_window_appearance(window, cx);
        let appearance_subscription = cx.observe_window_appearance(window, |_, window, cx| {
            let _ = settings::apply_window_appearance(window, cx);
        });
        let resize_subscription = cx.observe(&resize_state, move |view, state, cx| {
            let state_snapshot = state.read(cx);
            if state_snapshot.container_size() <= px(0.) {
                return;
            }
            let Some(sidebar_width) = state_snapshot.sizes().first().copied() else {
                return;
            };
            let sidebar_width_f32 = sidebar_width.as_f32();

            if !view.sidebar_collapsed {
                if sidebar_width_f32 < app_layout::APP_SIDEBAR_COLLAPSE_THRESHOLD.as_f32() {
                    view.sidebar_collapsed = true;
                    let state = state.clone();
                    let _ = cx.with_window(cx.entity_id(), move |window, app| {
                        state.update(app, |state, cx| {
                            state.resize_panel(
                                0,
                                app_layout::APP_SIDEBAR_COLLAPSED_WIDTH,
                                window,
                                cx,
                            );
                        });
                    });
                    cx.notify();
                } else {
                    view.last_expanded_sidebar_width = sidebar_width.clamp(
                        app_layout::APP_SIDEBAR_MIN_WIDTH,
                        app_layout::APP_SIDEBAR_MAX_WIDTH,
                    );
                }
            } else if sidebar_width_f32 >= app_layout::APP_SIDEBAR_COLLAPSE_THRESHOLD.as_f32() {
                view.sidebar_collapsed = false;
                view.last_expanded_sidebar_width = sidebar_width.clamp(
                    app_layout::APP_SIDEBAR_MIN_WIDTH,
                    app_layout::APP_SIDEBAR_MAX_WIDTH,
                );
                cx.notify();
            }
        });
        Self {
            resize_state,
            sidebar_collapsed: false,
            last_expanded_sidebar_width: app_layout::APP_SIDEBAR_WIDTH,
            screen: AppScreen::Workspace,
            _runtime: runtime,
            history_view,
            settings_view,
            _resize_subscription: resize_subscription,
            _appearance_subscription: appearance_subscription,
        }
    }

    fn set_screen(&mut self, screen: AppScreen, cx: &mut Context<Self>) {
        self.screen = screen;
        cx.notify();
    }

    fn toggle_sidebar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = if self.sidebar_collapsed {
            self.sidebar_collapsed = false;
            self.last_expanded_sidebar_width
        } else {
            self.sidebar_collapsed = true;
            app_layout::APP_SIDEBAR_COLLAPSED_WIDTH
        };

        self.resize_state.update(cx, |state, state_cx| {
            state.resize_panel(0, target, window, state_cx);
        });
        cx.notify();
    }
}

impl Render for AppView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app_view = cx.weak_entity();
        let on_toggle_sidebar = Rc::new(move |_window: &mut Window, app: &mut App| {
            let _ = app_view.update_in(app, |view, window, cx| {
                view.toggle_sidebar(window, cx);
            });
        });
        let app_view = cx.weak_entity();
        let on_screen_change = Rc::new(move |screen: AppScreen, app: &mut App| {
            let _ = app_view.update(app, |view, cx| view.set_screen(screen, cx));
        });

        let sidebar = resizable_panel()
            .size(if self.sidebar_collapsed {
                app_layout::APP_SIDEBAR_COLLAPSED_WIDTH
            } else {
                self.last_expanded_sidebar_width
            })
            .size_range(app_layout::APP_SIDEBAR_COLLAPSED_WIDTH..app_layout::APP_SIDEBAR_MAX_WIDTH)
            .fixed()
            .flex_none()
            .child(NavigationView {
                collapsed: self.sidebar_collapsed,
                active_screen: self.screen,
                on_toggle: on_toggle_sidebar,
                on_screen_change,
            });

        let content = match self.screen {
            AppScreen::Workspace => h_resizable("main-three-pane-workspace")
                .with_state(&self.resize_state)
                .child(sidebar)
                .child(
                    resizable_panel()
                        .size_range(app_layout::APP_PANE_MIN_WIDTH..Pixels::MAX)
                        .child(CanvasView),
                )
                .child(
                    resizable_panel()
                        .size_range(app_layout::APP_PANE_MIN_WIDTH..Pixels::MAX)
                        .child(OutputView),
                )
                .into_any_element(),
            AppScreen::History => h_resizable("main-history-screen")
                .with_state(&self.resize_state)
                .child(sidebar)
                .child(
                    resizable_panel()
                        .size_range(app_layout::APP_PANE_MIN_WIDTH..Pixels::MAX)
                        .child(self.history_view.clone()),
                )
                .into_any_element(),
            AppScreen::Settings => h_resizable("main-settings-screen")
                .with_state(&self.resize_state)
                .child(sidebar)
                .child(
                    resizable_panel()
                        .size_range(app_layout::APP_PANE_MIN_WIDTH..Pixels::MAX)
                        .child(self.settings_view.clone()),
                )
                .into_any_element(),
        };

        v_flex()
            .id("optiscan-workspace")
            .size_full()
            .bg(cx.theme().background)
            .child(TitleBarView {
                screen: self.screen,
            })
            .child(content)
    }
}
