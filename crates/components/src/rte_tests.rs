use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Entity, TestAppContext, WindowOptions, init, open_window, px, size,
};

use crate::rte_model::{RteCommand, char_len};
use crate::rte_view::RichTextEditor;

fn open_rte(
    cx: &mut TestAppContext,
    configure: impl FnOnce(&mut RichTextEditor, &mut gpui_kit::Context<RichTextEditor>) + 'static,
) -> (gpui_kit::AnyWindowHandle, Entity<RichTextEditor>) {
    cx.update(|cx| {
        init(cx);
    });
    let _ = cx.update(|cx| {
        open_window(WindowOptions::default(), cx, move |window, cx| {
            cx.new(|cx| {
                let mut rte = RichTextEditor::new(window, cx);
                configure(&mut rte, cx);
                rte
            })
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
                .downcast::<RichTextEditor>()
                .expect("RichTextEditor")
        })
        .unwrap();
    (handle, view)
}

#[gpui_kit::test]
fn rte_toolbar_accessible_and_applies_decorations(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.simulate_window_resize(handle, size(px(1200.), px(900.)));
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |rte, cx| {
            rte.load("hello", Default::default(), window, cx);
        });
        window.render_frame(cx);
        let id = 1u64;
        assert!(window.find(("ocr-note", id)).visible());
        assert!(window.find(("ocr-note-toolbar", id)).visible());
        assert!(window.find(("ocr-note-editor", id)).visible());
        assert!(window.try_find(("ocr-note-count", id)).is_none());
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
        let rte = view.read(cx);
        assert_eq!(rte.text(cx), "hello");
        assert_eq!(rte.decorations().bullet_ranges().len(), 1);
    })
    .unwrap();
}

#[gpui_kit::test]
fn rte_accepts_keyboard_text(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-editor", 1u64), cx);
        let editor = view.read(cx).editor().clone();
        editor.update(cx, |state, cx| {
            state.insert("hello", window, cx);
        });
        view.update(cx, |rte, cx| rte.pull_for_test(window, cx));
        window.render_frame(cx);
        assert_eq!(view.read(cx).text(cx), "hello");
    })
    .unwrap();
}

#[gpui_kit::test]
fn rte_sticky_bold_applies_to_next_chars(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-bold", 1u64), cx);
        assert!(view.read(cx).sticky().bold);
        window.click(("ocr-note-editor", 1u64), cx);
        let editor = view.read(cx).editor().clone();
        editor.update(cx, |state, cx| {
            state.insert("Hi", window, cx);
        });
        view.update(cx, |rte, cx| rte.pull_for_test(window, cx));
        window.render_frame(cx);
        let rte = view.read(cx);
        assert_eq!(rte.text(cx), "Hi");
        assert!(rte.decorations().inline.iter().any(|m| m.bold));
    })
    .unwrap();
}

#[gpui_kit::test]
fn rte_heading_and_numbered_list(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |rte, cx| {
            rte.load("one\ntwo\nthree", Default::default(), window, cx);
        });
        window.render_frame(cx);
        let editor = view.read(cx).editor().clone();
        editor.update(cx, |state, cx| {
            let len = state.value().len();
            state.set_selected_range(0..len, cx);
        });
        window.click(("ocr-note-heading-h1", 1u64), cx);
        window.render_frame(cx);
        {
            let rte = view.read(cx);
            assert_eq!(rte.decorations().blocks[0].heading, Some(1));
            assert_eq!(rte.text(cx), "one\ntwo\nthree");
        }
        view.update(cx, |rte, cx| {
            rte.apply_command(RteCommand::Heading(2), cx);
        });
        {
            assert_eq!(view.read(cx).decorations().blocks[0].heading, Some(2));
        }
        let editor = view.read(cx).editor().clone();
        editor.update(cx, |state, cx| {
            let len = state.value().len();
            state.set_selected_range(0..len, cx);
        });
        window.click(("ocr-note-ol", 1u64), cx);
        window.render_frame(cx);
        let rte = view.read(cx);
        let labels: Vec<_> = rte
            .decorations()
            .numbered_labels(&rte.text(cx))
            .into_iter()
            .map(|(_, s)| s)
            .collect();
        assert_eq!(labels, ["1.", "2.", "3."]);
    })
    .unwrap();
}

#[gpui_kit::test]
fn rte_indent_clear_and_link_empty_noop(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |rte, cx| {
            rte.load("item", Default::default(), window, cx);
        });
        window.render_frame(cx);
        window.click(("ocr-note-indent", 1u64), cx);
        window.render_frame(cx);
        assert!(view.read(cx).decorations().blocks[0].indent);
        window.click(("ocr-note-link", 1u64), cx);
        window.render_frame(cx);
        assert!(view.read(cx).decorations().inline.is_empty());
        window.click(("ocr-note-clear", 1u64), cx);
        window.render_frame(cx);
        assert!(view.read(cx).decorations().blocks.is_empty());
        assert_eq!(view.read(cx).text(cx), "item");
    })
    .unwrap();
}

#[gpui_kit::test]
fn rte_cap_disabled_allows_over_1000(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |rte, cx| {
            assert!(rte.char_cap().is_none());
            rte.load("x".repeat(1000), Default::default(), window, cx);
        });
        window.render_frame(cx);
        assert!(window.try_find(("ocr-note-count", 1u64)).is_none());
        let editor = view.read(cx).editor().clone();
        editor.update(cx, |state, cx| {
            state.insert("y", window, cx);
        });
        view.update(cx, |rte, cx| rte.pull_for_test(window, cx));
        window.render_frame(cx);
        let text = view.read(cx).text(cx);
        assert_eq!(char_len(&text), 1001);
        assert!(text.contains('y'));
    })
    .unwrap();
}

#[gpui_kit::test]
fn rte_cap_enabled_clamps(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
        rte.set_char_cap(Some(1000), cx);
    });
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |rte, cx| {
            rte.load("x".repeat(1000), Default::default(), window, cx);
        });
        window.render_frame(cx);
        assert!(window.find(("ocr-note-count", 1u64)).visible());
        let editor = view.read(cx).editor().clone();
        editor.update(cx, |state, cx| {
            state.insert("y", window, cx);
        });
        view.update(cx, |rte, cx| rte.pull_for_test(window, cx));
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let text = view.read(cx).text(cx);
        assert_eq!(char_len(&text), 1000);
        assert!(!text.contains('y'));
    })
    .unwrap();
}
