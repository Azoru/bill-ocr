use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, TestAppContext, WindowOptions, init, open_window, px, size};

use crate::bill_view::BillView;
use crate::note::{ListKind, NoteCommand, note_char_len};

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

#[gpui_kit::test]
fn note_toolbar_accessible_and_applies_decorations(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(1200.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("hello", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note", id)).visible());
        assert!(window.find(("ocr-note-toolbar", id)).visible());
        assert!(window.find(("ocr-note-count", id)).visible());
        assert!(window.find(("ocr-note-editor", id)).visible());
        assert!(window.try_find(("ocr-note-quote", id)).is_none());
        assert!(window.try_find(("ocr-note-todo", id)).is_none());
        assert!(window.try_find(("ocr-note-rule", id)).is_none());
        for (key, name) in [
            ("ocr-note-ul", "Danh sách"),
            ("ocr-note-ol", "Danh sách số"),
            ("ocr-note-link", "Liên kết"),
            ("ocr-note-strike", "Gạch ngang"),
            ("ocr-note-indent", "Thụt list"),
            ("ocr-note-clear", "Xóa định dạng"),
        ] {
            let snapshot = window.find((key, id));
            assert!(snapshot.visible());
            assert_eq!(snapshot.label().as_deref(), Some(name));
        }
        window.click(("ocr-note-ul", id), cx);
        window.render_frame(cx);
        let bill = view.read(cx).selected_bill().unwrap();
        assert_eq!(bill.note(), "hello");
        assert_eq!(bill.note_decorations().bullet_ranges().len(), 1);
    })
    .unwrap();
}

#[gpui_kit::test]
fn note_accepts_keyboard_text(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-editor", bill_id), cx);
        let editor = view.read(cx).note_editor().clone();
        editor.update(cx, |state, cx| {
            state.insert("hello", window, cx);
        });
        view.update(cx, |view, cx| view.pull_editor_for_test(cx));
        window.render_frame(cx);
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "hello");
        assert!(window.find(("ocr-note-count", bill_id)).visible());
    })
    .unwrap();
}

#[gpui_kit::test]
fn note_sticky_bold_applies_to_next_chars(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-bold", id), cx);
        assert!(view.read(cx).sticky().bold);
        window.click(("ocr-note-editor", id), cx);
        let editor = view.read(cx).note_editor().clone();
        editor.update(cx, |state, cx| {
            state.insert("Hi", window, cx);
        });
        view.update(cx, |view, cx| view.pull_editor_for_test(cx));
        window.render_frame(cx);
        let bill = view.read(cx).selected_bill().unwrap();
        assert_eq!(bill.note(), "Hi");
        assert!(bill.note_decorations().inline.iter().any(|m| m.bold));
    })
    .unwrap();
}

#[gpui_kit::test]
fn note_heading_and_numbered_list(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("one\ntwo\nthree", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let editor = view.read(cx).note_editor().clone();
        editor.update(cx, |state, cx| {
            let len = state.value().len();
            state.set_selected_range(0..len, cx);
        });
        window.click(("ocr-note-heading-h1", id), cx);
        window.render_frame(cx);
        {
            let bill = view.read(cx).selected_bill().unwrap();
            assert_eq!(bill.note_decorations().blocks[0].heading, Some(1));
            assert_eq!(bill.note(), "one\ntwo\nthree");
        }
        view.update(cx, |v, cx| {
            v.apply_note_command(NoteCommand::Heading(2), window, cx);
        });
        {
            let bill = view.read(cx).selected_bill().unwrap();
            assert_eq!(bill.note_decorations().blocks[0].heading, Some(2));
        }
        let editor = view.read(cx).note_editor().clone();
        editor.update(cx, |state, cx| {
            let len = state.value().len();
            state.set_selected_range(0..len, cx);
        });
        window.click(("ocr-note-ol", id), cx);
        window.render_frame(cx);
        let bill = view.read(cx).selected_bill().unwrap();
        let labels: Vec<_> = bill
            .note_decorations()
            .numbered_labels(bill.note())
            .into_iter()
            .map(|(_, s)| s)
            .collect();
        assert_eq!(labels, ["1.", "2.", "3."]);
    })
    .unwrap();
}

#[gpui_kit::test]
fn note_indent_clear_and_link_empty_noop(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| view.set_note_text("item", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-indent", id), cx);
        window.render_frame(cx);
        assert!(view.read(cx).selected_bill().unwrap().note_decorations().blocks[0].indent);
        window.click(("ocr-note-link", id), cx);
        window.render_frame(cx);
        assert!(
            view.read(cx)
                .selected_bill()
                .unwrap()
                .note_decorations()
                .inline
                .is_empty()
        );
        window.click(("ocr-note-clear", id), cx);
        window.render_frame(cx);
        let d = view.read(cx).selected_bill().unwrap().note_decorations();
        assert!(d.blocks.is_empty());
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "item");
    })
    .unwrap();
}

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

#[gpui_kit::test]
fn note_cap_1000(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| view.set_note_text("x".repeat(1000), cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-editor", id), cx);
        let editor = view.read(cx).note_editor().clone();
        editor.update(cx, |state, cx| {
            state.insert("y", window, cx);
        });
        window.render_frame(cx);
        let note = view.read(cx).selected_bill().unwrap().note().to_string();
        assert_eq!(note_char_len(&note), 1000);
        assert!(!note.contains('y'));
        assert!(window.find(("ocr-note-count", id)).visible());
    })
    .unwrap();
}
