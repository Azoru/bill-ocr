//! Kiểm thử interaction GPUI của rich-text editor và trạng thái toolbar. Crate liên quan: `components`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use gpui_kit::base::Root;
use gpui_kit::test::{ElementSnapshot, TestWindowExt as _};
use gpui_kit::{
    AppContext as _, Entity, TestAppContext, WindowOptions, init, open_window, px, size,
};

use crate::rte_model::{ListKind, RteDecorations, char_len};
use crate::rte_view::{FONT_SIZES, RichTextEditor};

// Hàm `open_rte` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `open_rte` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn open_rte(
    cx: &mut TestAppContext,
    configure: impl FnOnce(&mut RichTextEditor, &mut gpui_kit::Context<RichTextEditor>) + 'static,
) -> (gpui_kit::AnyWindowHandle, Entity<RichTextEditor>) {
    cx.update(|cx| {
        init(cx);
    });
    drop(cx.update(|cx| {
        open_window(WindowOptions::default(), cx, move |window, cx| {
            cx.new(|cx| {
                let mut rte = RichTextEditor::new(window, cx);
                configure(&mut rte, cx);
                rte
            })
        })
    }));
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

// Hàm `rte_toolbar_accessible_and_applies_decorations` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_toolbar_accessible_and_applies_decorations` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
        assert!(window.find(("ocr-note-root", id)).visible());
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
            assert_eq!(snapshot.label(), Some(name));
        }
        window.click(("ocr-note-ul", id), cx);
        window.render_frame(cx);
        let rte = view.read(cx);
        assert_eq!(rte.text(cx), "hello");
        assert_eq!(rte.decorations().bullet_ranges(&rte.text(cx)).len(), 1);
    })
    .unwrap();
}

// Hàm `rte_accepts_keyboard_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_accepts_keyboard_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `rte_sticky_bold_applies_to_next_chars` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_sticky_bold_applies_to_next_chars` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
        assert!(!rte.decorations().bold.is_empty());
    })
    .unwrap();
}

// Hàm `rte_heading_and_numbered_list` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_heading_and_numbered_list` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[cfg(any())]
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
            assert_eq!(rte.decorations().lines[0].heading, Some(1));
            assert_eq!(rte.text(cx), "one\ntwo\nthree");
        }
        view.update(cx, |rte, cx| {
            rte.apply_command(RteCommand::Heading(2), cx);
        });
        {
            assert_eq!(view.read(cx).decorations().lines[0].heading, Some(2));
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

// Hàm `rte_indent_clear_and_link_empty_noop` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_indent_clear_and_link_empty_noop` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
        assert!(view.read(cx).decorations().lines[0].indent);
        window.click(("ocr-note-link", 1u64), cx);
        window.render_frame(cx);
        assert!(view.read(cx).decorations().link.is_empty());
        window.click(("ocr-note-clear", 1u64), cx);
        window.render_frame(cx);
        assert!(
            view.read(cx)
                .decorations()
                .lines
                .iter()
                .all(|b| *b == Default::default())
        );
        assert_eq!(view.read(cx).text(cx), "item");
    })
    .unwrap();
}

// Hàm `rte_cap_disabled_allows_over_1000` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_cap_disabled_allows_over_1000` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `rte_cap_enabled_clamps` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_cap_enabled_clamps` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `selected_or_checked` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `selected_or_checked` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn selected_or_checked(snapshot: &ElementSnapshot) -> bool {
    snapshot.selected() == Some(true) || snapshot.checked() == Some(true)
}

// Hàm `rte_toolbar_bold_selected_after_empty_toggle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_toolbar_bold_selected_after_empty_toggle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn rte_toolbar_bold_selected_after_empty_toggle(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let id = 1u64;
        let before = window.find(("ocr-note-bold", id));
        assert_ne!(before.selected(), Some(true));
        assert_ne!(before.checked(), Some(true));
        window.click(("ocr-note-bold", id), cx);
        window.render_frame(cx);
        assert!(view.read(cx).sticky().bold);
        let after = window.find(("ocr-note-bold", id));
        assert!(
            selected_or_checked(&after),
            "bold selected={:?} checked={:?}",
            after.selected(),
            after.checked()
        );
    })
    .unwrap();
}

// Hàm `rte_toolbar_ul_selected_on_bullet_line` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_toolbar_ul_selected_on_bullet_line` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn rte_toolbar_ul_selected_on_bullet_line(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.update_window(handle, |_, window, cx| {
        let mut decorations = RteDecorations::default();
        decorations.toggle_list("hello", 0..5, ListKind::Bullet);
        view.update(cx, |rte, cx| {
            rte.load("hello", decorations, window, cx);
        });
        window.render_frame(cx);
        let id = 1u64;
        let ul = window.find(("ocr-note-ul", id));
        let ol = window.find(("ocr-note-ol", id));
        assert!(selected_or_checked(&ul));
        assert_ne!(ol.selected(), Some(true));
        assert_ne!(ol.checked(), Some(true));
        assert_eq!(view.read(cx).decorations().bullet_ranges("hello").len(), 1);
    })
    .unwrap();
}

// Hàm `rte_toolbar_link_disabled_empty_and_selected_after_apply` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_toolbar_link_disabled_empty_and_selected_after_apply` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn rte_toolbar_link_disabled_empty_and_selected_after_apply(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |rte, cx| {
            rte.load("hello", Default::default(), window, cx);
        });
        window.render_frame(cx);
        let id = 1u64;
        let empty = window.find(("ocr-note-link", id));
        assert_eq!(empty.disabled(), Some(true));
        let editor = view.read(cx).editor().clone();
        editor.update(cx, |state, cx| {
            let len = state.value().len();
            state.set_selected_range(0..len, cx);
        });
        window.render_frame(cx);
        let enabled = window.find(("ocr-note-link", id));
        assert_ne!(enabled.disabled(), Some(true));
        window.click(("ocr-note-link", id), cx);
        window.render_frame(cx);
        assert!(!view.read(cx).decorations().link.is_empty());
        let linked = window.find(("ocr-note-link", id));
        assert!(
            selected_or_checked(&linked),
            "link selected={:?} checked={:?} disabled={:?}",
            linked.selected(),
            linked.checked(),
            linked.disabled()
        );
    })
    .unwrap();
}

// Hàm `font_size_menu_uses_exact_allowed_values` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `font_size_menu_uses_exact_allowed_values` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn font_size_menu_uses_exact_allowed_values() {
    assert_eq!(
        FONT_SIZES,
        &[8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72]
    );
}

// Hàm `rte_toolbar_heading_label_and_selected` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_toolbar_heading_label_and_selected` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[cfg(any())]
#[gpui_kit::test]
fn rte_toolbar_heading_label_and_selected(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |rte, cx| {
            rte.load("title", Default::default(), window, cx);
        });
        window.render_frame(cx);
        let id = 1u64;
        let idle = window.find(("ocr-note-heading-h1", id));
        assert_eq!(idle.label(), Some("H1"));
        assert_ne!(idle.selected(), Some(true));
        view.update(cx, |rte, cx| {
            rte.apply_command(RteCommand::Heading(2), cx);
        });
        window.render_frame(cx);
        assert_eq!(view.read(cx).decorations().lines[0].heading, Some(2));
        let h2 = window.find(("ocr-note-heading-h1", id));
        assert_eq!(h2.label(), Some("H2"));
        assert!(
            selected_or_checked(&h2),
            "heading selected={:?} checked={:?}",
            h2.selected(),
            h2.checked()
        );
        window.click(("ocr-note-heading-h1", id), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).decorations().lines[0].heading, None);
        let off = window.find(("ocr-note-heading-h1", id));
        assert_eq!(off.label(), Some("H2"));
        assert_ne!(off.selected(), Some(true));
        window.click(("ocr-note-heading-h1", id), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).decorations().lines[0].heading, Some(2));
        let on_again = window.find(("ocr-note-heading-h1", id));
        assert_eq!(on_again.label(), Some("H2"));
        assert!(selected_or_checked(&on_again));
    })
    .unwrap();
}

// Hàm `rte_heading_then_sticky_bold_clears_heading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_heading_then_sticky_bold_clears_heading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[cfg(any())]
#[gpui_kit::test]
fn rte_heading_then_sticky_bold_clears_heading(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |rte, cx| {
            rte.load("title", Default::default(), window, cx);
        });
        window.render_frame(cx);
        let id = 1u64;
        window.click(("ocr-note-heading-h1", id), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).decorations().lines[0].heading, Some(1));
        window.click(("ocr-note-bold", id), cx);
        window.render_frame(cx);
        assert!(view.read(cx).sticky().bold);
        assert!(
            view.read(cx)
                .decorations()
                .lines
                .iter()
                .all(|b| b.heading.is_none())
        );
        let heading = window.find(("ocr-note-heading-h1", id));
        assert_ne!(heading.selected(), Some(true));
        window.click(("ocr-note-heading-h1", id), cx);
        window.render_frame(cx);
        assert_eq!(
            view.read(cx)
                .decorations()
                .block_active("title", 0..0)
                .heading,
            Some(1)
        );
        assert!(!view.read(cx).sticky().bold);
        let bold = window.find(("ocr-note-bold", id));
        assert_ne!(bold.selected(), Some(true));
        assert_ne!(bold.checked(), Some(true));
    })
    .unwrap();
}

// Hàm `rte_toolbar_heading_main_click_applies_h1_when_none` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rte_toolbar_heading_main_click_applies_h1_when_none` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[cfg(any())]
#[gpui_kit::test]
fn rte_toolbar_heading_main_click_applies_h1_when_none(cx: &mut TestAppContext) {
    let (handle, view) = open_rte(cx, |rte, cx| {
        rte.set_id_prefix("ocr-note", cx);
        rte.set_instance_id(1, cx);
    });
    cx.update_window(handle, |_, window, cx| {
        view.update(cx, |rte, cx| {
            rte.load("title", Default::default(), window, cx);
        });
        window.render_frame(cx);
        let id = 1u64;
        window.click(("ocr-note-heading-h1", id), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).decorations().lines[0].heading, Some(1));
        let on = window.find(("ocr-note-heading-h1", id));
        assert_eq!(on.label(), Some("H1"));
        assert!(selected_or_checked(&on));
        window.click(("ocr-note-heading-h1", id), cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).decorations().lines[0].heading, None);
    })
    .unwrap();
}
