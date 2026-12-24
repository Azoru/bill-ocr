//! AppShell và các màn hình cấp cửa sổ; nối bill workspace, history, settings và notification. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use crate::appearance::{ThemePreference, appearance, apply_theme};
use crate::settings::{ApplySettings, initialize_settings, settings_controller};
use crate::services::{initialize_services};
use app_assets::IconName;
use bills::{BillView, BillViewEvent, HistoryView};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{Icon, WindowExt as _};
use gpui_kit::component::{
    Selectable as _, Sizable as _, Theme, ThemeMode, TitleBar,
    button::{Button, ButtonVariants as _},
    h_flex, h_resizable,
    label::Label,
    resizable_panel,
    sidebar::{Sidebar, SidebarCollapsible, SidebarFooter, SidebarMenu, SidebarMenuItem},
    stepper::{Stepper, StepperItem},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Thanh tiêu đề tiếng Việt (A3). Không bo góc cửa sổ ở đây (A4 blocked).
pub const WINDOW_TITLE: &str = "OCR hóa đơn";

/// A7: `ResizablePanel::size` nhận Pixels. Ảnh hẹp hơn preview để ưu tiên kết quả.
pub const OCR_IMAGE_PANE_INITIAL: Pixels = px(320.);
/// A7: panel preview/kết quả rộng hơn panel ảnh.
pub const OCR_PREVIEW_PANE_INITIAL: Pixels = px(480.);

/// Ba màn trong một cửa sổ (A12). Mặc định OCR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppScreen {
    #[default]
    Ocr,
    History,
    Settings,
}

/// Một cửa sổ: TitleBar + Sidebar + nội dung. Không Dock, không Toolbar (A13).
pub struct AppShell {
    screen: AppScreen,
    ocr: Entity<BillView>,
    history: Entity<HistoryView>,
    settings_focus: FocusHandle,
    appearance_sub: Option<Subscription>,
}

// Khối `impl` liên kết hành vi của `AppShell` với các trait hoặc method được khai báo bên trong.
impl AppShell {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        initialize_settings(window, cx);
        initialize_services(window, cx);
        let ocr = cx.new(|cx| BillView::new(window, cx));
        let notification_window = window.window_handle();
        let _ = cx.subscribe(&ocr, move |_shell, _view, event: &BillViewEvent, cx| {
            let BillViewEvent::ImageRejected { path } = event;
            let path = path.clone();
            let _ = notification_window.update(cx, move |_, window, cx| {
                window.push_notification(
                    gpui_kit::component::notification::Notification::error(format!(
                        "Không thể mở ảnh: {path}"
                    ))
                    .title("Ảnh không hợp lệ"),
                    cx,
                );
            });
        });
        Self {
            screen: AppScreen::Ocr,
            ocr,
            history: cx.new(|cx| HistoryView::new(window, cx)),
            settings_focus: cx.focus_handle(),
            appearance_sub: None,
        }
    }

    // Hàm `follow_system_appearance` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `follow_system_appearance` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn follow_system_appearance(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.appearance_sub = Some(window.observe_window_appearance({
            let this = cx.weak_entity();
            move |window, cx| {
                if this.upgrade().is_none() {
                    return;
                }
                if appearance(cx).theme == ThemePreference::Auto {
                    Theme::change(ThemeMode::from(window.appearance()), Some(window), cx);
                }
            }
        }));
    }

    /// Hàm `screen` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `screen` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn screen(&self) -> AppScreen {
        self.screen
    }

    /// Hàm `show_ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `show_ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn show_ocr(&mut self, cx: &mut Context<Self>) {
        self.screen = AppScreen::Ocr;
        tracing::debug!(screen = "ocr", "screen selected");
        cx.notify();
    }

    /// Hàm `show_history` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `show_history` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn show_history(&mut self, cx: &mut Context<Self>) {
        self.screen = AppScreen::History;
        tracing::debug!(screen = "history", "screen selected");
        cx.notify();
    }

    /// Hàm `show_settings` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `show_settings` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn show_settings(&mut self, cx: &mut Context<Self>) {
        self.screen = AppScreen::Settings;
        tracing::debug!(screen = "settings", "screen selected");
        cx.notify();
    }

    /// Hàm `ocr_view` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `ocr_view` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn ocr_view(&self) -> &Entity<BillView> {
        &self.ocr
    }

    /// Hàm `history_view` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `history_view` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn history_view(&self) -> &Entity<HistoryView> {
        &self.history
    }

    /// Finish the selected mock OCR job as loaded; notify only if background (J2).
    pub fn finish_mock_ocr_loaded(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ok = self
            .ocr
            .update(cx, |ocr, cx| ocr.complete_selected_mock_ocr(cx));
        if ok {
            crate::notify::notify_ocr_if_background(
                window,
                cx,
                crate::notify::OcrNotifyKind::Success,
            );
        }
    }

    /// Finish the selected mock OCR job as failed; notify only if background (J2).
    pub fn finish_mock_ocr_failed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ok = self
            .ocr
            .update(cx, |ocr, cx| ocr.fail_selected_mock_ocr(cx));
        if ok {
            crate::notify::notify_ocr_if_background(
                window,
                cx,
                crate::notify::OcrNotifyKind::Failed,
            );
        }
    }
}

// Khối `impl` liên kết hành vi của `AppShell` với các trait hoặc method được khai báo bên trong.
impl Render for AppShell {
    // Hàm `render` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `render` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        let screen = self.screen;
        let density_size = appearance(cx).density.size();

        div()
            .track_focus(&self.settings_focus)
            .on_action(cx.listener(|this, _: &ApplySettings, window, cx| {
                if this.screen == AppScreen::Settings {
                    settings_controller(cx).update(cx, |settings, cx| settings.apply(window, cx));
                }
            }))
            .flex()
            .flex_col()
            .size_full()
            .child(TitleBar::new().child(Label::new(WINDOW_TITLE)))
            .child(
                h_flex()
                    .id("app-shell-content")
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(
                        Sidebar::new("app-sidebar")
                            .collapsible(SidebarCollapsible::None)
                            .child(
                                SidebarMenu::new()
                                    .child(
                                        SidebarMenuItem::new("OCR")
                                            .id("nav-ocr")
                                            .active(screen == AppScreen::Ocr)
                                            .on_click({
                                                let this = this.clone();
                                                move |_, _, cx| {
                                                    let _ = this.update(cx, |shell, cx| {
                                                        shell.show_ocr(cx);
                                                    });
                                                }
                                            }),
                                    )
                                    .child(
                                        SidebarMenuItem::new("Lịch sử")
                                            .id("nav-history")
                                            .active(screen == AppScreen::History)
                                            .on_click({
                                                let this = this.clone();
                                                move |_, _, cx| {
                                                    let _ = this.update(cx, |shell, cx| {
                                                        shell.show_history(cx);
                                                    });
                                                }
                                            }),
                                    ),
                            )
                            .footer(
                                SidebarFooter::new().child(
                                    Button::new("app-settings")
                                        .ghost()
                                        .with_size(density_size)
                                        .icon(IconName::Cog6Tooth.solid())
                                        .tooltip("Cài đặt")
                                        .selected(screen == AppScreen::Settings)
                                        .on_click({
                                            let this = this.clone();
                                            move |_, _, cx| {
                                                let _ = this.update(cx, |shell, cx| {
                                                    shell.show_settings(cx);
                                                });
                                            }
                                        }),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .id("app-page")
                            .flex()
                            .flex_1()
                            // .min_w_0()
                            // .min_h_0()
                            .child(match screen {
                                AppScreen::Ocr => ocr_page(self.ocr.clone(), cx),
                                AppScreen::History => history_page(self.history.clone()),
                                AppScreen::Settings => settings_page(cx),
                            }),
                    ),
            )
    }
}

// Hàm `ocr_result_view` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `ocr_result_view` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn ocr_result_view(ocr: Entity<BillView>, cx: &App) -> impl IntoElement {
    let (step, completed, text) = ocr.read_with(cx, |view: &BillView, _| {
        view.selected_ocr_view_state()
            .map(|(step, completed, text)| (Some(step), completed, text))
            .unwrap_or((None, false, None))
    });

    v_flex()
        // .bg(gpui::green())
        .id("ocr-result-view")
        .test_support()
        .size_full()
        .justify_start()
        .items_center()
        .when(completed, |this| {
            this.child(
                div()
                    .id("ocr-result-content")
                    .test_support()
                    .flex_shrink_0()
                    .child(Label::new(text.unwrap_or_default())),
            )
        })
        .when(!completed, |this| this.child(
            if let Some(step) = step {
                h_flex()
                    .size_full()
                    .justify_center()
                    .items_center()
                    .child(div().w_1_2().h_full().flex_shrink_0())
                    .child(
                        Stepper::new("ocr-result-stepper")
                            .vertical()
                            .large()
                            .disabled(true)
                            .selected_index(step)
                            .items([
                                StepperItem::new()
                                    .pb_6()
                                    .child(v_flex().child("Chuẩn bị ảnh")),
                                StepperItem::new()
                                    .pb_6()
                                    .child(v_flex().child("Xếp hàng")),
                                StepperItem::new()
                                    .pb_6()
                                    .child(v_flex().child("Phân tích ảnh")),
                                StepperItem::new()
                                    .pb_6()
                                    .child(v_flex().child("Kiểm tra kết quả")),
                                StepperItem::new()
                                    .pb_6()
                                    .child(v_flex().child("Kiểm tra ngữ pháp")),
                                StepperItem::new()
                                    .pb_6()
                                    .child(v_flex().child("Hoàn tất")),
                            ])
                    )
            } else {
                h_flex()
                    .size_full()
                    .justify_center()
                    .items_center()
                    .child(Icon::new(IconName::Document.outline()).large())
            }
        ))
}

// Hàm `ocr_page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `ocr_page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn ocr_page(ocr: Entity<BillView>, cx: &App) -> AnyElement {
    h_resizable("ocr-split")
        .child(
            resizable_panel().size(OCR_IMAGE_PANE_INITIAL).child(
                div()
                    .id("ocr-image-pane")
                    .test_support()
                    .size_full()
                    // .min_w_0()
                    // .min_h_0()
                    .p_4()
                    .child(ocr.clone()),
            ),
        )
        .child(
            resizable_panel().size(OCR_PREVIEW_PANE_INITIAL).child(
                div()
                    .id("ocr-preview-pane")
                    .test_support()
                    .size_full()
                    .p_4()
                    .child(ocr_result_view(ocr.clone(), cx)),
            ),
        )
        .into_any_element()
}

// Hàm `history_page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `history_page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn history_page(history: Entity<HistoryView>) -> AnyElement {
    div()
        .id("screen-history")
        .test_support()
        .size_full()
        .min_h_0()
        .child(history)
        .into_any_element()
}

// Hàm `settings_page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `settings_page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn settings_page(cx: &App) -> AnyElement {
    div()
        .id("screen-settings")
        .test_support()
        .size_full()
        .min_h_0()
        .min_w_0()
        .child(crate::settings::settings_page(cx))
        .into_any_element()
}

/// Hàm `app_window_options` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `app_window_options` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn app_window_options() -> WindowOptions {
    TitleBar::window_options()
}

/// Mở đúng một cửa sổ; Root do `gpui_kit::open_window` gắn lớp ngoài (A1, A2).
pub fn open_app_window(cx: &mut App) -> Task<Result<(AnyWindowHandle, Entity<AppShell>)>> {
    assert!(cx.windows().is_empty(), "bill-ocr không mở cửa sổ thứ hai");
    open_window(app_window_options(), cx, |window, cx| {
        let view = cx.new(|cx| AppShell::new(window, cx));
        apply_theme(cx);
        view.update(cx, |shell, cx| {
            shell.follow_system_appearance(window, cx);
        });
        view
    })
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::{
        AppScreen, AppShell, OCR_IMAGE_PANE_INITIAL, OCR_PREVIEW_PANE_INITIAL, WINDOW_TITLE,
        app_window_options, open_app_window,
    };
    use gpui_kit::base::Root;
    use gpui_kit::test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _};
    use gpui_kit::{
        App, AppContext as _, ElementId, MouseButton, TestAppContext, Window, init, px, size,
    };

    // Hàm `click_labeled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `click_labeled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn click_labeled(window: &mut Window, label: &str, cx: &mut App) {
        let pos = window
            .within("app-sidebar")
            .find_by_label(label)
            .bounds()
            .center();
        window.pointer_move(pos, None, cx);
        window.pointer_down(pos, MouseButton::Left, cx);
        window.pointer_up(pos, MouseButton::Left, cx);
    }

    // Hàm `open_shell` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `open_shell` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn open_shell(
        cx: &mut TestAppContext,
    ) -> (gpui_kit::AnyWindowHandle, gpui_kit::Entity<AppShell>) {
        cx.update(|cx| {
            init(cx);
        });
        let _ = cx.update(open_app_window);
        cx.run_until_parked();
        let handle = cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
            cx.windows()[0]
        });
        let root = handle.downcast::<Root>().expect("Root là lớp ngoài cùng");
        let view = root
            .read_with(cx, |root, _| {
                root.view()
                    .clone()
                    .downcast::<AppShell>()
                    .expect("AppShell")
            })
            .unwrap();
        (handle, view)
    }

    // Hàm `title_bar_window_options_are_custom_modern` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `title_bar_window_options_are_custom_modern` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn title_bar_window_options_are_custom_modern() {
        let options = app_window_options();
        let titlebar = options.titlebar.expect("TitleBar owns the chrome");
        assert!(titlebar.appears_transparent);
        assert!(options.app_owns_titlebar_drag);
        assert!(titlebar.title.is_none());
    }

    // Hàm `window_title_is_vietnamese` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `window_title_is_vietnamese` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn window_title_is_vietnamese() {
        assert_eq!(WINDOW_TITLE, "OCR hóa đơn");
    }

    // Hàm `default_screen_is_ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `default_screen_is_ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn default_screen_is_ocr() {
        assert_eq!(AppScreen::default(), AppScreen::Ocr);
    }

    // Hàm `preview_pane_starts_wider_than_image` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `preview_pane_starts_wider_than_image` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn preview_pane_starts_wider_than_image() {
        assert!(OCR_PREVIEW_PANE_INITIAL > OCR_IMAGE_PANE_INITIAL);
    }

    // Hàm `windows_msvc_flags_are_present` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `windows_msvc_flags_are_present` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn windows_msvc_flags_are_present() {
        let config = include_str!("../../../.cargo/config.toml");
        assert!(config.contains("x86_64-pc-windows-msvc"));
        assert!(config.contains("+crt-static"));
    }

    // Hàm `init_once_opens_one_window_with_root_and_title_bar` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `init_once_opens_one_window_with_root_and_title_bar` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn init_once_opens_one_window_with_root_and_title_bar(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
        });
        let root = handle.downcast::<Root>().expect("Root là lớp ngoài cùng");
        let root_view = root.read_with(cx, |root, _| root.view().clone()).unwrap();
        assert_eq!(root_view.entity_id(), view.entity_id());
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find("title-bar").visible());
            assert!(window.try_find("dock").is_none());
            assert!(window.try_find("dock-area").is_none());
            assert!(window.try_find("toolbar").is_none());
        })
        .unwrap();
    }

    // Hàm `refuses_a_second_window` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `refuses_a_second_window` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    #[should_panic(expected = "không mở cửa sổ thứ hai")]
    fn refuses_a_second_window(cx: &mut TestAppContext) {
        let _ = open_shell(cx);
        let _ = cx.update(open_app_window);
    }

    // Hàm `resize_handle_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `resize_handle_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn resize_handle_id() -> ElementId {
        ElementId::NamedInteger("resizable-handle".into(), 0)
    }

    // Hàm `ocr_is_default_with_resizable_split` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `ocr_is_default_with_resizable_split` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn ocr_is_default_with_resizable_split(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        view.read_with(cx, |shell, _| {
            assert_eq!(shell.screen(), AppScreen::Ocr);
        });
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find_by_label("OCR").visible());
            assert!(window.find_by_label("Lịch sử").visible());
            let image = window.find("ocr-image-pane");
            let preview = window.find("ocr-preview-pane");
            assert!(image.visible());
            assert!(preview.visible());
            assert!(
                preview.bounds().size.width > image.bounds().size.width,
                "A7: preview pane wider than image pane"
            );
            assert!(window.find(resize_handle_id()).visible());
            assert!(window.try_find("screen-history").is_none());
            assert!(window.try_find("screen-settings").is_none());
            assert!(window.try_find("dock").is_none());
            assert!(window.try_find("dock-area").is_none());
            assert!(window.try_find("toolbar").is_none());
        })
        .unwrap();
    }

    // Hàm `settings_gear_replaces_page_in_same_window` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `settings_gear_replaces_page_in_same_window` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn settings_gear_replaces_page_in_same_window(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        cx.simulate_window_resize(handle, size(px(1200.), px(800.)));
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("app-settings", cx);
            window.render_frame(cx);
            assert!(window.find("screen-settings").visible());
            assert!(!window.find_all_by_label("Mật độ").is_empty());
            assert!(window.try_find("ocr-image-pane").is_none());
            assert!(window.try_find("ocr-preview-pane").is_none());
        })
        .unwrap();
        view.read_with(cx, |shell, _| {
            assert_eq!(shell.screen(), AppScreen::Settings);
        });
        cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
        });
    }

    // Hàm `three_screens_share_one_window` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `three_screens_share_one_window` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn three_screens_share_one_window(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            click_labeled(window, "Lịch sử", cx);
            window.render_frame(cx);
            assert!(window.find("screen-history").visible());
            assert!(window.try_find("ocr-image-pane").is_none());
        })
        .unwrap();
        view.read_with(cx, |shell, _| {
            assert_eq!(shell.screen(), AppScreen::History);
        });

        cx.update_window(handle, |_, window, cx| {
            window.click("app-settings", cx);
            window.render_frame(cx);
            assert!(window.find("screen-settings").visible());
        })
        .unwrap();
        view.read_with(cx, |shell, _| {
            assert_eq!(shell.screen(), AppScreen::Settings);
        });

        cx.update_window(handle, |_, window, cx| {
            click_labeled(window, "OCR", cx);
            window.render_frame(cx);
            assert!(window.find(resize_handle_id()).visible());
            assert!(window.find("ocr-image-pane").visible());
        })
        .unwrap();
        view.read_with(cx, |shell, _| {
            assert_eq!(shell.screen(), AppScreen::Ocr);
        });
        cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
        });
    }

    // Hàm `settings_page_shows_vietnamese_theme_and_density` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `settings_page_shows_vietnamese_theme_and_density` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn settings_page_shows_vietnamese_theme_and_density(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        cx.simulate_window_resize(handle, size(px(1200.), px(800.)));
        cx.update(|cx| {
            view.update(cx, |shell, cx| shell.show_settings(cx));
        });
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find("screen-settings").visible());
            assert!(!window.find_all_by_label("Giao diện").is_empty());
            assert!(!window.find_all_by_label("Chủ đề").is_empty());
            assert!(!window.find_all_by_label("Mật độ").is_empty());
            assert_eq!(cx.windows().len(), 1);
        })
        .unwrap();
        cx.update(|cx| {
            let appearance = crate::appearance::appearance(cx);
            assert_eq!(appearance.density, crate::Density::Spacious);
            assert_eq!(appearance.theme, crate::ThemePreference::Auto);
        });
    }

    // Hàm `ocr_page_has_attachment_and_dialog_controls` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `ocr_page_has_attachment_and_dialog_controls` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn ocr_page_has_attachment_and_dialog_controls(cx: &mut TestAppContext) {
        let (handle, _) = open_shell(cx);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find("ocr-attachment").visible());
            assert!(window.find("open-image-dialog").visible());
            assert!(window.find_by_label("Mở ảnh").visible());
            assert!(window.try_find("ocr-carousel").is_none());
            assert!(window.try_find("ocr-shimmer").is_none());
            assert_eq!(cx.windows().len(), 1);
        })
        .unwrap();
    }

    // Hàm `dialog_open_shows_image_and_shimmer_for_png` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `dialog_open_shows_image_and_shimmer_for_png` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn dialog_open_shows_image_and_shimmer_for_png(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("open-image-dialog", cx);
        })
        .unwrap();
        assert!(cx.did_prompt_for_paths());
        cx.simulate_path_prompt_response(|_| Some(vec![std::path::PathBuf::from("hoa-don.png")]));
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find(("ocr-image", 1u64)).visible());
            assert!(window.find("ocr-shimmer").visible());
            assert!(
                window
                    .within("ocr-preview-pane")
                    .find("ocr-result-stepper")
                    .visible()
            );
            assert!(
                window
                    .within("ocr-image-pane")
                    .try_find("ocr-result-stepper")
                    .is_none()
            );
            assert!(
                window
                    .within("ocr-preview-pane")
                    .try_find("ocr-result-content")
                    .is_none()
            );
            assert!(window.try_find("ocr-carousel").is_none());
        })
        .unwrap();
        view.read_with(cx, |shell, cx| {
            let ocr = shell.ocr_view().read(cx);
            assert_eq!(ocr.workspace().current_session().len(), 1);
            assert!(ocr.selected_bill().unwrap().ocr().is_loading());
        });
    }

    // Hàm `attachment_center_click_prompts_only_once` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `attachment_center_click_prompts_only_once` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn attachment_center_click_prompts_only_once(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find("ocr-attachment").visible());
            window.click("ocr-attachment", cx);
        })
        .unwrap();
        assert!(cx.did_prompt_for_paths());
        cx.simulate_path_prompt_response(|_| None);
        cx.run_until_parked();
        assert!(
            !cx.did_prompt_for_paths(),
            "attachment click opened a second path prompt"
        );
        view.read_with(cx, |shell, cx| {
            assert!(
                shell
                    .ocr_view()
                    .read(cx)
                    .workspace()
                    .current_session()
                    .is_empty()
            );
        });
    }

    // Hàm `attachment_open_refuses_heic` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `attachment_open_refuses_heic` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn attachment_open_refuses_heic(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("ocr-attachment", cx);
        })
        .unwrap();
        cx.simulate_path_prompt_response(|_| Some(vec![std::path::PathBuf::from("phone.heic")]));
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.try_find(("ocr-image", 1u64)).is_none());
            assert!(window.try_find("ocr-shimmer").is_none());
        })
        .unwrap();
        view.read_with(cx, |shell, cx| {
            assert!(
                shell
                    .ocr_view()
                    .read(cx)
                    .workspace()
                    .current_session()
                    .is_empty()
            );
        });
        cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
        });
    }

    // Hàm `history_page_lists_sessions_without_notes` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `history_page_lists_sessions_without_notes` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn history_page_lists_sessions_without_notes(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        cx.simulate_window_resize(handle, size(px(1200.), px(800.)));
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            click_labeled(window, "Lịch sử", cx);
            window.render_frame(cx);
            assert!(window.find("screen-history").visible());
            assert!(window.find("history-list").visible());
            assert!(window.find(("history-session", 1u64)).visible());
            assert!(window.find("history-search").visible());
            assert!(window.try_find("ocr-note-toolbar").is_none());
            assert!(window.find("history-carousel").visible());
        })
        .unwrap();
        view.read_with(cx, |shell, cx| {
            assert_eq!(shell.screen(), AppScreen::History);
            assert_eq!(
                shell.history_view().read(cx).layout(),
                bills::HistoryLayout::List
            );
        });
        cx.update_window(handle, |_, window, cx| {
            window.click("history-layout-details", cx);
            window.render_frame(cx);
            assert!(window.find("history-details").visible());
            window.click("history-layout-icons", cx);
            window.render_frame(cx);
            assert!(window.find("history-icons").visible());
        })
        .unwrap();
        cx.update_window(handle, |_, window, cx| {
            click_labeled(window, "OCR", cx);
            window.render_frame(cx);
            assert!(window.find("ocr-image-pane").visible());
        })
        .unwrap();
    }

    // Hàm `two_bills_show_carousel` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `two_bills_show_carousel` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[gpui_kit::test]
    fn two_bills_show_carousel(cx: &mut TestAppContext) {
        let (handle, view) = open_shell(cx);
        cx.update(|cx| {
            view.update(cx, |shell, cx| {
                shell.ocr_view().update(cx, |ocr, cx| {
                    ocr.open_paths(
                        [
                            std::path::PathBuf::from("a.jpg"),
                            std::path::PathBuf::from("b.jpeg"),
                        ],
                        cx,
                    );
                });
            });
        });
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find("ocr-carousel").visible());
            assert!(window.find(("ocr-image", 2u64)).visible());
            assert!(window.find("ocr-shimmer").visible());
        })
        .unwrap();
        view.read_with(cx, |shell, cx| {
            let ocr = shell.ocr_view().read(cx);
            assert_eq!(ocr.workspace().current_session().len(), 2);
            assert_eq!(ocr.selected_bill_id().unwrap().raw(), 2);
        });
    }
}
