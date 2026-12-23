//! Module `history_ui_tests` của crate `bills`, chứa các kiểu và hàm phục vụ capability tương ứng. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, TestAppContext, WindowOptions, init, open_window, px, size};

use crate::history::{HistoryLayout, HistoryView};

// Hàm `open_history` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `open_history` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn open_history(
    cx: &mut TestAppContext,
) -> (gpui_kit::AnyWindowHandle, gpui_kit::Entity<HistoryView>) {
    cx.update(|cx| {
        init(cx);
    });
    let _ = cx.update(|cx| {
        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| HistoryView::new(window, cx))
        })
    });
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
                .downcast::<HistoryView>()
                .expect("HistoryView")
        })
        .unwrap();
    (handle, view)
}

// Hàm `lists_sessions_and_hides_notes` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `lists_sessions_and_hides_notes` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn lists_sessions_and_hides_notes(cx: &mut TestAppContext) {
    let (handle, view) = open_history(cx);
    cx.simulate_window_resize(handle, size(px(1000.), px(800.)));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("history-list").visible());
        assert!(window.find(("history-session", 1u64)).visible());
        assert!(window.find(("history-session", 2u64)).visible());
        assert!(window.find(("history-session", 3u64)).visible());
        assert!(window.try_find("ocr-note-toolbar").is_none());
        assert!(window.try_find(("ocr-note", 0u64)).is_none());
        assert!(window.try_find(("ocr-note", 1u64)).is_none());
        assert!(window.find("history-ocr-text").visible());
        assert!(window.try_find("history-carousel").is_none());
    })
    .unwrap();
    view.read_with(cx, |history, _| {
        assert_eq!(history.layout(), HistoryLayout::List);
        assert_eq!(history.selected_session_id().unwrap().raw(), 1);
        assert!(
            !history
                .workspace()
                .session(history.selected_session_id().unwrap())
                .unwrap()
                .bills()[0]
                .note()
                .is_empty()
        );
    });
}

// Hàm `three_layouts_switch` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `three_layouts_switch` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn three_layouts_switch(cx: &mut TestAppContext) {
    let (handle, view) = open_history(cx);
    cx.simulate_window_resize(handle, size(px(1000.), px(800.)));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click("history-layout-details", cx);
        window.render_frame(cx);
        assert!(window.find("history-details").visible());
        assert!(window.find("history-details-header").visible());
        assert!(window.try_find("history-list").is_none());
    })
    .unwrap();
    view.read_with(cx, |history, _| {
        assert_eq!(history.layout(), HistoryLayout::Details);
    });
    cx.update_window(handle, |_, window, cx| {
        window.click("history-layout-icons", cx);
        window.render_frame(cx);
        assert!(window.find("history-icons").visible());
        assert!(window.find(("history-icon", 1u64)).visible());
        assert!(window.try_find("history-details").is_none());
    })
    .unwrap();
    view.read_with(cx, |history, _| {
        assert_eq!(history.layout(), HistoryLayout::LargeIcon);
    });
    cx.update_window(handle, |_, window, cx| {
        window.click("history-layout-list", cx);
        window.render_frame(cx);
        assert!(window.find("history-list").visible());
    })
    .unwrap();
}

// Hàm `search_by_name_hides_other_sessions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `search_by_name_hides_other_sessions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn search_by_name_hides_other_sessions(cx: &mut TestAppContext) {
    let (handle, view) = open_history(cx);
    cx.simulate_window_resize(handle, size(px(1000.), px(800.)));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click("history-search", cx);
        window.render_frame(cx);
        assert_eq!(window.find("history-search").focused(), Some(true));
        window.input("phieu-kho", cx);
        window.render_frame(cx);
        assert_eq!(window.find("history-search").value(), Some("phieu-kho"));
        assert!(window.find(("history-session", 2u64)).visible());
        assert!(window.try_find(("history-session", 1u64)).is_none());
        assert!(window.try_find(("history-session", 3u64)).is_none());
    })
    .unwrap();
    view.read_with(cx, |history, cx| {
        assert_eq!(history.search_query(cx), "phieu-kho");
        assert_eq!(history.visible_sessions(cx).len(), 1);
        assert_eq!(history.visible_sessions(cx)[0].raw(), 2);
    });
}

// Hàm `loading_session_has_no_committed_table` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `loading_session_has_no_committed_table` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn loading_session_has_no_committed_table(cx: &mut TestAppContext) {
    let (handle, view) = open_history(cx);
    cx.simulate_window_resize(handle, size(px(1000.), px(800.)));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("history-session", 3u64), cx);
        window.render_frame(cx);
        assert!(window.try_find("history-ocr-text").is_none());
        assert!(window.try_find("ocr-note-toolbar").is_none());
        assert!(window.try_find("history-carousel").is_none());
    })
    .unwrap();
    view.read_with(cx, |history, _| {
        assert_eq!(history.selected_session_id().unwrap().raw(), 3);
    });
}
