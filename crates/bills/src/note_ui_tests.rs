//! Module `note_ui_tests` của crate `bills`, chứa các kiểu và hàm phục vụ capability tương ứng. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, TestAppContext, WindowOptions, init, open_window, px, size};

use crate::bill_view::BillView;
use crate::model::BillId;
use crate::note::{ListKind, note_char_len};

// Hàm `open_bill_view` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `open_bill_view` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn open_bill_view(
    cx: &mut TestAppContext,
) -> (gpui_kit::AnyWindowHandle, gpui_kit::Entity<BillView>) {
    cx.update(|cx| {
        init(cx);
    });
    let _ = cx.update(|cx| {
        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| BillView::new(window, cx))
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
                .downcast::<BillView>()
                .expect("BillView")
        })
        .unwrap();
    (handle, view)
}

// Hàm `note_on_ocr_with_count_and_toolbar` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `note_on_ocr_with_count_and_toolbar` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn note_on_ocr_with_count_and_toolbar(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(1200.), px(900.)));
    view.update(cx, |view, cx| {
        view.open_paths([std::path::PathBuf::from("a.jpg")], cx);
        view.set_note_text("hello", cx);
    });
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-root", id)).visible());
        assert!(window.find(("ocr-note-toolbar", id)).visible());
        assert!(window.find(("ocr-note-count", id)).visible());
        assert!(window.find(("ocr-note-editor", id)).visible());
        window.click(("ocr-note-ul", id), cx);
        window.render_frame(cx);
        let bill = view.read(cx).selected_bill().unwrap();
        assert_eq!(bill.note(), "hello");
        assert_eq!(bill.note_decorations().bullet_ranges(bill.note()).len(), 1);
    })
    .unwrap();
}

// Hàm `note_bill_switch_restores_text_and_decorations` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `note_bill_switch_restores_text_and_decorations` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn note_bill_switch_restores_text_and_decorations(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(900.), px(900.)));
    view.update(cx, |view, cx| {
        view.open_paths(
            [
                std::path::PathBuf::from("a.jpg"),
                std::path::PathBuf::from("b.png"),
            ],
            cx,
        );
    });
    let (first, second) = view.read_with(cx, |v, _| {
        let bills = v.workspace().current_session().bills();
        (bills[0].id(), bills[1].id())
    });
    view.update(cx, |view, cx| {
        view.select_bill_for_test(first, cx);
        view.set_note_text("alpha", cx);
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let current = view.read(cx).selected_bill_id().unwrap().raw();
        window.click(("ocr-note-ul", current), cx);
        window.render_frame(cx);
        view.update(cx, |view, cx| view.select_bill_for_test(second, cx));
        window.render_frame(cx);
        view.update(cx, |view, cx| view.set_note_text("beta", cx));
        window.render_frame(cx);
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "beta");
        view.update(cx, |view, cx| view.select_bill_for_test(first, cx));
        window.render_frame(cx);
        let bill = view.read(cx).selected_bill().unwrap();
        assert_eq!(bill.note(), "alpha");
        assert_eq!(bill.note_decorations().first_list_kind(), ListKind::Bullet);
    })
    .unwrap();
}

// Hàm `carousel_is_not_rendered` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `carousel_is_not_rendered` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn carousel_is_not_rendered(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(1200.), px(900.)));
    view.update(cx, |view, cx| {
        view.open_paths(
            [
                std::path::PathBuf::from("a.jpg"),
                std::path::PathBuf::from("b.png"),
            ],
            cx,
        );
    });

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("ocr-carousel").is_none());
        assert!(window.try_find("ocr-carousel-previous-slot").is_none());
        assert!(window.try_find("ocr-carousel-content-slot").is_none());
        assert!(window.try_find("ocr-carousel-next-slot").is_none());
    })
    .unwrap();
}

// Hàm `selecting_attachment_uses_its_bill_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `selecting_attachment_uses_its_bill_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn selecting_attachment_uses_its_bill_id(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(1200.), px(900.)));
    view.update(cx, |view, cx| {
        let unrendered_bill = view
            .workspace_mut()
            .current_session_mut()
            .add_bill()
            .expect("bill ID available");
        view.open_paths(
            [
                std::path::PathBuf::from("a.jpg"),
                std::path::PathBuf::from("b.png"),
            ],
            cx,
        );
        let rendered_bill = view.workspace().current_session().bills()[1].id();
        assert_ne!(unrendered_bill, rendered_bill);
    });
    let expected = view.read_with(cx, |view, _| {
        view.workspace().current_session().bills()[1].id()
    });

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-attachment-image", expected.raw()), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).selected_bill_id(), Some(expected));
    })
    .unwrap();
}

// Hàm `ensure_selected_bill_chooses_last_bill_when_selection_is_none` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `ensure_selected_bill_chooses_last_bill_when_selection_is_none` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn ensure_selected_bill_chooses_last_bill_when_selection_is_none(cx: &mut TestAppContext) {
    let (_handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.open_paths(
            [
                std::path::PathBuf::from("a.jpg"),
                std::path::PathBuf::from("b.png"),
                std::path::PathBuf::from("c.jpeg"),
            ],
            cx,
        );
        view.workspace_mut()
            .current_session_mut()
            .set_selected_bill_id(None);
        view.set_note_text("last", cx);
        let last = view
            .workspace()
            .current_session()
            .bills()
            .last()
            .unwrap()
            .id();
        assert_eq!(view.selected_bill_id(), Some(last));
    });
}

// Hàm `ensure_selected_bill_chooses_nearest_lower_bill_for_stale_selection` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `ensure_selected_bill_chooses_nearest_lower_bill_for_stale_selection` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn ensure_selected_bill_chooses_nearest_lower_bill_for_stale_selection(cx: &mut TestAppContext) {
    let (_handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.open_paths(
            [
                std::path::PathBuf::from("a.jpg"),
                std::path::PathBuf::from("b.png"),
                std::path::PathBuf::from("c.jpeg"),
            ],
            cx,
        );
        let bills = view.workspace().current_session().bills();
        let stale = bills[1].id();
        let expected = bills[0].id();
        view.workspace_mut()
            .current_session_mut()
            .remove_bill(stale);
        view.workspace_mut()
            .current_session_mut()
            .set_selected_bill_id(Some(stale));
        view.set_note_text("nearest", cx);
        assert_eq!(view.selected_bill_id(), Some(expected));
    });
}

// Hàm `ensure_selected_bill_chooses_smallest_greater_bill_when_no_lower_exists` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `ensure_selected_bill_chooses_smallest_greater_bill_when_no_lower_exists` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn ensure_selected_bill_chooses_smallest_greater_bill_when_no_lower_exists(
    cx: &mut TestAppContext,
) {
    let (_handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.open_paths(
            [
                std::path::PathBuf::from("a.jpg"),
                std::path::PathBuf::from("b.png"),
                std::path::PathBuf::from("c.jpeg"),
            ],
            cx,
        );
        let bills = view.workspace().current_session().bills();
        let first = bills[0].id();
        let stale = BillId::new(first.raw().saturating_sub(1));
        let expected = bills[0].id();
        view.workspace_mut()
            .current_session_mut()
            .set_selected_bill_id(Some(stale));
        view.set_note_text("nearest greater", cx);
        assert_eq!(view.selected_bill_id(), Some(expected));
    });
}

// Hàm `ensure_selected_bill_leaves_empty_session_empty` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `ensure_selected_bill_leaves_empty_session_empty` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn ensure_selected_bill_leaves_empty_session_empty(cx: &mut TestAppContext) {
    let (_handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.set_note_text("no attachment", cx);
        assert!(view.workspace().current_session().is_empty());
        assert_eq!(view.selected_bill_id(), None);
    });
}

// Hàm `note_cap_1000` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `note_cap_1000` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn note_cap_1000(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.open_paths([std::path::PathBuf::from("a.jpg")], cx);
        view.set_note_text("x".repeat(1000), cx);
    });
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-editor", id), cx);
        let editor = view.read(cx).note_editor(cx);
        editor.update(cx, |state, cx| {
            state.insert("y", window, cx);
        });
        view.update(cx, |view, cx| view.pull_editor_for_test(window, cx));
        window.render_frame(cx);
        let note = view.read(cx).selected_bill().unwrap().note().to_string();
        assert_eq!(note_char_len(&note), 1000);
        assert!(!note.contains('y'));
        assert!(window.find(("ocr-note-count", id)).visible());
    })
    .unwrap();
}
