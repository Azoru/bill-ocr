//! Module `notify_ui_tests` của crate `app`, chứa các kiểu và hàm phục vụ capability tương ứng. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use crate::notify::{
    OCR_FAIL_MESSAGE, OCR_FAIL_TITLE, OCR_SUCCESS_MESSAGE, OCR_SUCCESS_TITLE, OcrNotifyKind,
    notify_ocr_if_background, push_ocr_notification, window_is_background,
};
use crate::shell::{AppShell, open_app_window};
use gpui_kit::base::Root;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, Entity, TestAppContext, init};

// Hàm `open_shell` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `open_shell` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn open_shell(cx: &mut TestAppContext) -> (gpui_kit::AnyWindowHandle, Entity<AppShell>) {
    cx.update(|cx| {
        init(cx);
        cx.set_reduce_motion(true);
    });
    let _ = cx.update(open_app_window);
    cx.run_until_parked();
    let handle = cx.update(|cx| {
        assert_eq!(cx.windows().len(), 1);
        cx.windows()[0]
    });
    let root = handle.downcast::<Root>().expect("Root");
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

// Hàm `start_loading_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `start_loading_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn start_loading_bill(view: &Entity<AppShell>, cx: &mut TestAppContext) {
    cx.update(|cx| {
        view.update(cx, |shell, cx| {
            shell.ocr_view().update(cx, |ocr, cx| {
                ocr.open_paths([std::path::PathBuf::from("hoa-don.png")], cx);
            });
        });
    });
}

// Hàm `ocr_notify_copy_is_vietnamese` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `ocr_notify_copy_is_vietnamese` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn ocr_notify_copy_is_vietnamese() {
    assert_eq!(OCR_SUCCESS_TITLE, "OCR thành công");
    assert_eq!(OCR_SUCCESS_MESSAGE, "Đã nhận dạng hóa đơn.");
    assert_eq!(OCR_FAIL_TITLE, "OCR thất bại");
    assert_eq!(OCR_FAIL_MESSAGE, "Không nhận dạng được hóa đơn.");
}

// Hàm `background_window_shows_success_notification_on_mock_ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `background_window_shows_success_notification_on_mock_ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn background_window_shows_success_notification_on_mock_ocr(cx: &mut TestAppContext) {
    let (handle, view) = open_shell(cx);
    start_loading_bill(&view, cx);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(
            window_is_background(window),
            "kit TestAppContext leaves the window inactive; that is the J2 background path"
        );
        view.update(cx, |shell, cx| {
            shell.finish_mock_ocr_loaded(window, cx);
        });
        window.render_frame(cx);
        assert!(window.find("notification").visible());
        assert_eq!(window.notifications(cx).len(), 1);
        assert!(
            view.read(cx)
                .ocr_view()
                .read(cx)
                .selected_bill()
                .map(|b| b.ocr().is_loaded())
                .unwrap_or(false)
        );
    })
    .unwrap();
}

// Hàm `background_window_shows_fail_notification_on_mock_ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `background_window_shows_fail_notification_on_mock_ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn background_window_shows_fail_notification_on_mock_ocr(cx: &mut TestAppContext) {
    let (handle, view) = open_shell(cx);
    start_loading_bill(&view, cx);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window_is_background(window), "expected an inactive window");
        view.update(cx, |shell, cx| {
            shell.finish_mock_ocr_failed(window, cx);
        });
        window.render_frame(cx);
        assert!(window.find("notification").visible());
        assert_eq!(window.notifications(cx).len(), 1);
        view.read_with(cx, |shell, cx| {
            assert!(
                shell
                    .ocr_view()
                    .read(cx)
                    .selected_bill()
                    .unwrap()
                    .ocr()
                    .is_failed()
            );
        });
    })
    .unwrap();
}

// Hàm `focused_window_skips_notification_j1_blocked` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `focused_window_skips_notification_j1_blocked` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
#[ignore = "test platform may ignore window activation; requires a platform with real activation"]
fn focused_window_skips_notification_j1_blocked(cx: &mut TestAppContext) {
    let (handle, _) = open_shell(cx);
    cx.update_window(handle, |_, window, cx| {
        window.activate_window();
        window.render_frame(cx);
        assert!(
            !window_is_background(window),
            "window activation unsupported; focused behavior was not tested"
        );
        notify_ocr_if_background(window, cx, OcrNotifyKind::Success);
        window.render_frame(cx);
        assert!(window.try_find("notification").is_none());
        assert!(window.notifications(cx).is_empty());
    })
    .unwrap();
}

// Hàm `root_shows_success_notification_from_helper` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `root_shows_success_notification_from_helper` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn root_shows_success_notification_from_helper(cx: &mut TestAppContext) {
    let (handle, _) = open_shell(cx);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        push_ocr_notification(window, cx, OcrNotifyKind::Success);
        window.render_frame(cx);
        assert!(window.find("notification").visible());
        assert_eq!(window.notifications(cx).len(), 1);
    })
    .unwrap();
}
