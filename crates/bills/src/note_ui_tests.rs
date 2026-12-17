use gpui_kit::base::Root;
use gpui_kit::test::{TestAppContextExt as _, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AppContext as _, ElementInputHandler, TestAppContext, WindowOptions, init, open_window, point, px, size};
use gpui_kit::test::TestInput;

use crate::bill_view::BillView;
use crate::note::NoteCommand;

fn open_bill_view(
    cx: &mut TestAppContext,
) -> (gpui_kit::AnyWindowHandle, gpui_kit::Entity<BillView>) {
    cx.update(|cx| {
        init(cx);
    });
    let _ = cx.update(|cx| {
        open_window(WindowOptions::default(), cx, |_, cx| cx.new(BillView::new))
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
async fn note_reveals_caret_after_multiline_input(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", bill_id), cx);
        let text = "line\n".repeat(30);
        window.input(&text, cx);
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), text);
    }).unwrap();
    cx.wait_for(handle, std::time::Duration::from_secs(1), |window, cx| {
        let viewport = window.find(("ocr-note-scroll", bill_id)).bounds();
        let view = view.read(cx);
        let layout = view.note_layout.borrow();
        let layout = layout.as_ref().unwrap();
        let caret = layout.position_for_index(view.note_selection.end).unwrap();
        caret.y >= viewport.top() && caret.y + layout.line_height() <= viewport.bottom()
    }).await;
    cx.update_window(handle, |_, window, cx| {
        window.press(if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" }, cx);
        window.press("left", cx);
        assert_eq!(view.read(cx).note_selection, 0..0);
    }).unwrap();
    cx.wait_for(handle, std::time::Duration::from_secs(1), |window, cx| {
        let viewport = window.find(("ocr-note-scroll", bill_id)).bounds();
        let view = view.read(cx);
        let layout = view.note_layout.borrow();
        let layout = layout.as_ref().unwrap();
        let caret = layout.position_for_index(0).unwrap();
        caret.y >= viewport.top() && caret.y + layout.line_height() <= viewport.bottom()
    }).await;
}

#[gpui_kit::test]
async fn note_reveals_caret_after_soft_wrapped_input(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(500.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    let text = "word ".repeat(190);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", bill_id), cx);
        window.input(&text, cx);
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), text);
    }).unwrap();
    cx.wait_for(handle, std::time::Duration::from_secs(1), |window, cx| {
        let viewport = window.find(("ocr-note-scroll", bill_id)).bounds();
        let view = view.read(cx);
        let layout = view.note_layout.borrow();
        let layout = layout.as_ref().unwrap();
        let first = layout.position_for_index(0).unwrap();
        let caret = layout.position_for_index(view.note_selection.end).unwrap();
        assert!(caret.y > first.y, "text must wrap");
        caret.y >= viewport.top() && caret.y + layout.line_height() <= viewport.bottom()
    }).await;
}

#[gpui_kit::test]
fn note_click_positions_caret_on_wrapped_text(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("word ".repeat(120), cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let buffer = window.find(("ocr-note-buffer", bill_id));
        assert!(buffer.visible());
        let bounds = buffer.bounds();
        let (first, later, height) = view.read(cx).note_layout.borrow().as_ref().map(|layout| {
            let first = layout.position_for_index(0).unwrap();
            let later = (1..600).filter_map(|i| layout.position_for_index(i)).find(|p| p.y > first.y).expect("text must wrap");
            (first, later, layout.line_height())
        }).unwrap();
        assert!(later.y > first.y, "text must actually wrap");
        window.click_at(("ocr-note-buffer", bill_id), point(later.x - bounds.origin.x + px(1.), later.y - bounds.origin.y + height / 2.), cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).focused().unwrap_or(false));
        let selected = view.read(cx).note_selection.clone();
        assert!(selected.is_empty());
        assert!(selected.start > 0, "click on a wrapped row must move the caret");
        window.input("X", cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).selected_bill().unwrap().note().as_bytes()[selected.start], b'X');
    }).unwrap();
}

#[gpui_kit::test]
async fn note_drag_beyond_viewport_autoscrolls_while_held(cx: &mut TestAppContext) {
    use gpui_kit::{InputEvent as _, MouseButton, MouseDownEvent, MouseMoveEvent};
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("line\n".repeat(80), cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let viewport = window.find(("ocr-note-scroll", id)).bounds();
        assert!(window.find(("ocr-note-buffer", id)).visible());
        let start = point(viewport.left() + px(5.), viewport.top() + px(5.));
        let outside = point(start.x, viewport.bottom() + px(10.));
        window.dispatch_event(MouseDownEvent { button: MouseButton::Left, position: start, modifiers: Default::default(), click_count: 1, first_mouse: false }.to_platform_input(), cx);
        window.render_frame(cx);
        window.dispatch_event(MouseMoveEvent { position: outside, modifiers: Default::default(), pressed_button: Some(MouseButton::Left) }.to_platform_input(), cx);
        window.render_frame(cx);
    }).unwrap();
    cx.wait_for(handle, std::time::Duration::from_millis(500), |window, cx| {
        window.find(("ocr-note-scroll", id)).visible() && view.read(cx).note_scroll.offset().y < px(0.)
    }).await;
    let first = view.read_with(cx, |v, _| (v.note_scroll.offset().y, v.note_selection.end));
    cx.wait_for(handle, std::time::Duration::from_secs(1), |window, cx| {
        window.find(("ocr-note-scroll", id)).visible()
            && view.read(cx).note_scroll.offset().y < first.0
            && view.read(cx).note_selection.end > first.1
    }).await;
    cx.update_window(handle, |_, window, cx| {
        use gpui_kit::MouseUpEvent;
        assert!(window.find(("ocr-note-buffer", id)).visible());
        let viewport = window.find(("ocr-note-scroll", id)).bounds();
        let outside = point(viewport.left() + px(5.), viewport.bottom() + px(10.));
        window.dispatch_event(MouseUpEvent { button: MouseButton::Left, position: outside, modifiers: Default::default(), click_count: 1 }.to_platform_input(), cx);
        assert!(!view.read(cx).note_dragging);
        assert!(view.read(cx).note_drag_task.is_none());
    }).unwrap();
}

#[gpui_kit::test]
fn note_drag_selects_text_at_pointer_positions(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("abcdef", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
        let (start, end, height) = view.read(cx).note_layout.borrow().as_ref().map(|layout| {
            (layout.position_for_index(1).unwrap(), layout.position_for_index(4).unwrap(), layout.line_height())
        }).unwrap();
        window.drag(point(start.x + px(1.), start.y + height / 2.), point(end.x + px(1.), end.y + height / 2.), cx);
        window.render_frame(cx);
        let selection = view.read(cx).note_selection.clone();
        assert!(selection.start < selection.end);
        let before = view.read(cx).selected_bill().unwrap().note().to_owned();
        window.input("X", cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), format!("{}X{}", &before[..selection.start], &before[selection.end..]));
    }).unwrap();
}

#[gpui_kit::test]
fn note_drag_release_outside_finishes_selection(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("abcdef", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let buffer = window.find(("ocr-note-buffer", bill_id));
        assert!(buffer.visible());
        let (start, height) = view.read(cx).note_layout.borrow().as_ref().map(|layout| {
            (layout.position_for_index(1).unwrap(), layout.line_height())
        }).unwrap();
        window.drag(point(start.x + px(1.), start.y + height / 2.), point(start.x, buffer.bounds().bottom() + px(20.)), cx);
        window.render_frame(cx);
        assert!(!view.read(cx).note_dragging);
        assert_eq!(view.read(cx).note_selection.end, 6);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
    }).unwrap();
}

#[gpui_kit::test]
fn note_ignores_drag_started_outside_buffer(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("abcdef", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let buffer = window.find(("ocr-note-buffer", bill_id));
        assert!(buffer.visible());
        let (start, end, height) = view.read(cx).note_layout.borrow().as_ref().map(|layout| {
            (layout.position_for_index(0).unwrap(), layout.position_for_index(4).unwrap(), layout.line_height())
        }).unwrap();
        window.click_at(("ocr-note-buffer", bill_id), point(start.x - buffer.bounds().origin.x + px(1.), start.y - buffer.bounds().origin.y + height / 2.), cx);
        let before = view.read(cx).note_selection.clone();
        window.drag(point(end.x, buffer.bounds().origin.y - px(5.)), point(end.x, end.y + height / 2.), cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
        assert_eq!(view.read(cx).note_selection, before);
    }).unwrap();
}

#[gpui_kit::test]
fn note_blank_viewport_accepts_input(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("a", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let viewport = window.find(("ocr-note-scroll", id)).bounds();
        window.click_at(("ocr-note-scroll", id), point(px(5.), viewport.size.height - px(5.)), cx);
        window.input("X", cx);
        window.render_frame(cx);
        assert_eq!(window.find(("ocr-note-buffer", id)).focused(), Some(true));
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "aX");
    }).unwrap();
}

#[gpui_kit::test]
fn note_backspace_deletes_a_grapheme(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| view.set_note_text("ae\u{301}", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", id), cx);
        window.press(if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" }, cx);
        window.press("right", cx);
        window.press("backspace", cx);
        window.render_frame(cx);
        assert_eq!(window.find(("ocr-note-buffer", id)).focused(), Some(true));
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "a");
    }).unwrap();
}

#[gpui_kit::test]
fn note_grapheme_navigation_and_forward_delete(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| view.set_note_text("a👩‍💻e\u{301}b", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", id), cx);
        window.press(if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" }, cx);
        window.press("left", cx);
        window.press("right", cx);
        window.press("shift-right", cx);
        assert_eq!(&view.read(cx).selected_bill().unwrap().note()[view.read(cx).note_selection.clone()], "👩‍💻");
        window.press("left", cx);
        window.press("delete", cx);
        window.render_frame(cx);
        assert_eq!(window.find(("ocr-note-buffer", id)).focused(), Some(true));
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "ae\u{301}b");
    }).unwrap();
}

#[gpui_kit::test]
fn note_vertical_and_line_keys_select_unicode(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("a🦀b\nx🦀z", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", id), cx);
        window.press(if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" }, cx);
        window.press("left", cx);
        window.press("down", cx);
        window.press("shift-end", cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", id)).visible());
        assert_eq!(view.read(cx).note_selection, 7..13);
        window.input("Q", cx);
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "a🦀b\nQ");
    }).unwrap();
}

#[gpui_kit::test]
fn note_clipboard_replaces_selection_and_respects_limit(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| view.set_note_text("a🦀b", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", id), cx);
        window.press(if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" }, cx);
        window.press(if cfg!(target_os = "macos") { "cmd-c" } else { "ctrl-c" }, cx);
        assert_eq!(cx.read_from_clipboard().and_then(|item| item.text()).as_deref(), Some("a🦀b"));
        window.press(if cfg!(target_os = "macos") { "cmd-x" } else { "ctrl-x" }, cx);
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "");
        window.press(if cfg!(target_os = "macos") { "cmd-v" } else { "ctrl-v" }, cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", id)).visible());
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "a🦀b");
        view.update(cx, |v, cx| { v.set_note_text("x".repeat(999), cx); v.note_selection = 999..999; });
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string("🦀y".into()));
        window.render_frame(cx);
        window.press(if cfg!(target_os = "macos") { "cmd-v" } else { "ctrl-v" }, cx);
        let note = view.read(cx).selected_bill().unwrap().note();
        assert_eq!(note.chars().count(), 1000);
        assert!(note.ends_with('🦀'));
    }).unwrap();
}

#[gpui_kit::test]
fn note_moves_through_soft_wrapped_rows(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(500.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("word ".repeat(60), cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", id), cx);
        window.press(if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" }, cx);
        window.press("left", cx);
        window.press("shift-down", cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", id)).visible());
        let selection = view.read(cx).note_selection.clone();
        assert_eq!(selection.start, 0);
        assert!(selection.end > 0 && selection.end < 300);
        let layout = view.read(cx).note_layout.borrow();
        let layout = layout.as_ref().unwrap();
        let rows = crate::note_editor::note_rows(layout, view.read(cx).selected_bill().unwrap().note());
        let caret = crate::note_editor::note_position(layout, &rows, selection.end, view.read(cx).note_row).unwrap();
        assert!(caret.y > layout.position_for_index(0).unwrap().y);
    }).unwrap();
}

#[gpui_kit::test]
fn note_accepts_keyboard_text(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
        window.click(("ocr-note-buffer", bill_id), cx);
        window.input("hello", cx);
        window.render_frame(cx);
    })
    .unwrap();
    view.read_with(cx, |v, _| assert_eq!(v.selected_bill().unwrap().note(), "hello"));
}

#[gpui_kit::test]
fn note_keyboard_moves_and_deletes_unicode(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", bill_id), cx);
        window.input("a🦀b", cx);
        window.press("left", cx);
        window.press("backspace", cx);
        window.input("X", cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
    }).unwrap();
    view.read_with(cx, |v, _| assert_eq!(v.selected_bill().unwrap().note(), "aXb"));
}

#[gpui_kit::test]
fn note_keyboard_selection_formats_selected_text(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", bill_id), cx);
        window.input("abc", cx);
        window.press("shift-left", cx);
        window.press("shift-left", cx);
        window.render_frame(cx);
        window.click(("ocr-note-bold", bill_id), cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
    }).unwrap();
    view.read_with(cx, |v, _| assert_eq!(v.selected_bill().unwrap().note(), "a**bc**"));
}

#[gpui_kit::test]
fn note_select_all_replaces_text(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", bill_id), cx);
        window.input("abc", cx);
        window.press(if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" }, cx);
        window.input("x", cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
    }).unwrap();
    view.read_with(cx, |v, _| assert_eq!(v.selected_bill().unwrap().note(), "x"));
}

#[gpui_kit::test]
fn note_selection_reverses_direction(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", bill_id), cx);
        window.input("abc", cx);
        window.press("left", cx);
        window.press("shift-left", cx);
        window.press("shift-right", cx);
        window.press("shift-right", cx);
        window.input("X", cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
    }).unwrap();
    view.read_with(cx, |v, _| assert_eq!(v.selected_bill().unwrap().note(), "abX"));
}

#[gpui_kit::test]
fn note_enter_inserts_newline(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", bill_id), cx);
        window.input("a", cx);
        window.press("enter", cx);
        window.input("b", cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
    }).unwrap();
    view.read_with(cx, |v, _| assert_eq!(v.selected_bill().unwrap().note(), "a\nb"));
}

#[gpui_kit::test]
fn note_ime_cross_line_bounds_cover_first_line(cx: &mut TestAppContext) {
    use gpui_kit::InputHandler as _;
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| view.set_note_text("abc\ndef", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let buffer = window.find(("ocr-note-buffer", bill_id));
        assert!(buffer.visible());
        let (start, end, height) = view.read(cx).note_layout.borrow().as_ref().map(|layout| {
            (layout.position_for_index(1).unwrap(), layout.position_for_index(3).unwrap(), layout.line_height())
        }).unwrap();
        let mut input = ElementInputHandler::new(buffer.bounds(), view.clone());
        let bounds = input.bounds_for_range(1..6, window, cx).unwrap();
        assert_eq!(bounds.origin, start);
        assert_eq!(bounds.size.width, end.x - start.x);
        assert_eq!(bounds.size.height, height);
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "abc\ndef");
    }).unwrap();
}

#[gpui_kit::test]
fn note_composition_tracks_utf16_selection(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| view.set_note_text("A🦀Z", cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let bounds = window.find(("ocr-note-buffer", bill_id)).bounds();
        let mut input = TestInput::new(ElementInputHandler::new(bounds, view.clone()), window);
        input.compose_text(Some(1..3), "に🦀", Some(1..3), cx);
        assert_eq!(input.marked_text_range(cx), Some(1..4));
        assert_eq!(input.selected_text_range(cx).unwrap().range, 2..4);
        input.compose_text(None, "日本", Some(2..2), cx);
        assert_eq!(input.marked_text_range(cx), Some(1..3));
        input.commit_text("日本語", cx);
        assert_eq!(input.marked_text_range(cx), None);
    }).unwrap();
    view.read_with(cx, |v, _| assert_eq!(v.selected_bill().unwrap().note(), "A日本語Z"));
}

#[gpui_kit::test]
fn note_composition_clamps_unicode_and_selection(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| view.set_note_text("a".repeat(999), cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let bounds = window.find(("ocr-note-buffer", bill_id)).bounds();
        let mut input = TestInput::new(ElementInputHandler::new(bounds, view.clone()), window);
        input.compose_text(Some(999..999), "🦀文", Some(3..3), cx);
        assert_eq!(input.marked_text_range(cx), Some(999..1001));
        assert_eq!(input.selected_text_range(cx).unwrap().range, 1001..1001);
    }).unwrap();
    view.read_with(cx, |v, _| {
        let note = v.selected_bill().unwrap().note();
        assert_eq!(note.chars().count(), 1000);
        assert!(note.ends_with('🦀'));
    });
}

#[gpui_kit::test]
fn note_controls_exist_and_heading_defaults_to_h1(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(800.), px(900.)));
    view.update(cx, |view, cx| {
        view.set_note_text("hello", cx);
    });
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note", bill_id)).visible());
        assert!(window.find(("ocr-note-toolbar", bill_id)).visible());
        assert!(window.find(("ocr-note-bold", bill_id)).visible());
        assert!(window.find(("ocr-note-italic", bill_id)).visible());
        assert!(window.find(("ocr-note-heading", bill_id)).visible());
        assert_eq!(window.find_by_label("H1").label().as_deref(), Some("H1"));
        assert!(window.find(("ocr-note-quote", bill_id)).visible());
        assert!(window.find(("ocr-note-ul", bill_id)).visible());
        assert!(window.find(("ocr-note-ol", bill_id)).visible());
        assert!(window.find(("ocr-note-link", bill_id)).visible());
        assert!(window.find(("ocr-note-strike", bill_id)).visible());
        assert!(window.find(("ocr-note-todo", bill_id)).visible());
        assert!(window.find(("ocr-note-indent", bill_id)).visible());
        assert!(window.find(("ocr-note-rule", bill_id)).visible());
        assert!(window.find(("ocr-note-clear", bill_id)).visible());
        assert!(window.find(("ocr-note-count", bill_id)).visible());
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
    })
    .unwrap();
}

#[gpui_kit::test]
fn cannot_exceed_1000_and_commands_update_bill(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.set_note_text("a".repeat(1000), cx);
        assert!(!view.insert_note_text("z", cx));
        assert_eq!(view.selected_bill().unwrap().note().chars().count(), 1000);
        view.set_note_text("x", cx);
        view.apply_note_command(NoteCommand::Bold, cx);
    });
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-count", bill_id)).visible());
    })
    .unwrap();
    view.read_with(cx, |v, _| {
        assert_eq!(v.selected_bill().unwrap().note(), "**x**");
    });
}

#[gpui_kit::test]
fn italic_icon_control_formats_selected_text(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.set_note_text("one two three", cx);
        view.note_selection = 4..7;
    });
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-italic", bill_id)).visible());
        window.click(("ocr-note-italic", bill_id), cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-italic", bill_id)).visible());
    }).unwrap();
    view.read_with(cx, |v, _| {
        assert_eq!(v.selected_bill().unwrap().note(), "one *two* three");
    });
}

#[gpui_kit::test]
fn bold_control_formats_only_selected_text(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.set_note_text("one two three", cx);
        view.note_selection = 4..7;
    });
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-bold", bill_id)).visible());
        window.click(("ocr-note-bold", bill_id), cx);
        window.render_frame(cx);
    }).unwrap();
    view.read_with(cx, |v, _| {
        assert_eq!(v.selected_bill().unwrap().note(), "one **two** three");
        assert_eq!(v.note_selection, 11..11);
    });
}

#[gpui_kit::test]
fn formatting_at_limit_preserves_unselected_text(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.set_note_text(format!("{}tail", "x".repeat(996)), cx);
        view.note_selection = 0..1;
    });
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-bold", bill_id)).visible());
        window.click(("ocr-note-bold", bill_id), cx);
    }).unwrap();
    view.read_with(cx, |v, _| {
        let note = v.selected_bill().unwrap().note();
        assert_eq!(note.chars().count(), 1000);
        assert!(note.ends_with("tail"));
        assert_eq!(v.note_selection, 0..1);
    });
}

#[gpui_kit::test]
fn rejected_formatting_preserves_reversed_selection_and_composition(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |v, cx| { v.set_note_text("x".repeat(1000), cx); v.note_selection = 1..3; v.note_selection_reversed = true; v.note_marked = Some(1..3); v.note_row = Some(0); v.note_preferred_x = Some(px(12.)); });
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-bold", id)).visible());
        window.click(("ocr-note-bold", id), cx);
        window.render_frame(cx);
        let v = view.read(cx);
        assert_eq!(v.selected_bill().unwrap().note(), "x".repeat(1000));
        assert_eq!(v.note_selection, 1..3);
        assert!(v.note_selection_reversed);
        assert_eq!(v.note_marked, Some(1..3));
        assert_eq!(v.note_row, Some(0));
        assert_eq!(v.note_preferred_x, Some(px(12.)));
    }).unwrap();
}

#[gpui_kit::test]
fn note_ime_point_uses_nearest_utf16_boundary(cx: &mut TestAppContext) {
    use gpui_kit::InputHandler as _;
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |v, cx| v.set_note_text("a🦀b", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let buffer = window.find(("ocr-note-buffer", id));
        assert!(buffer.visible());
        let (a, b, height) = { let v = view.read(cx); let layout = v.note_layout.borrow(); let l = layout.as_ref().unwrap(); (l.position_for_index(1).unwrap(), l.position_for_index(5).unwrap(), l.line_height()) };
        let mut input = ElementInputHandler::new(buffer.bounds(), view.clone());
        assert_eq!(input.character_index_for_point(point(a.x + (b.x-a.x)*0.75, a.y + height/2.), window, cx), Some(3));
        assert_eq!(input.character_index_for_point(point(b.x + px(200.), b.y + height/2.), window, cx), Some(4));
        assert_eq!(input.character_index_for_point(point(a.x - px(200.), a.y + height/2.), window, cx), Some(0));
        assert_eq!(input.character_index_for_point(point(a.x, a.y - height), window, cx), Some(0));
        assert_eq!(input.character_index_for_point(point(a.x, a.y + height * 3.), window, cx), Some(4));
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "a🦀b");
    }).unwrap();
}

#[gpui_kit::test]
fn formatting_full_note_without_selection_preserves_original(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    let original = format!("{}tail", "x".repeat(996));
    view.update(cx, |view, cx| view.set_note_text(original.clone(), cx));
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-bold", bill_id)).visible());
        window.click(("ocr-note-bold", bill_id), cx);
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", bill_id)).visible());
    }).unwrap();
    view.read_with(cx, |v, _| assert_eq!(v.selected_bill().unwrap().note(), original));
}

#[gpui_kit::test]
fn bold_control_applies_markdown(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| {
        view.set_note_text("x", cx);
    });
    let bill_id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-bold", bill_id), cx);
        window.render_frame(cx);
    })
    .unwrap();
    view.read_with(cx, |v, _| {
        assert_eq!(v.selected_bill().unwrap().note(), "**x**");
    });
}

#[gpui_kit::test]
fn note_vertical_preserves_column_through_short_line(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |view, cx| view.set_note_text("abcdefghij\nx\nabcdefghij", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", id), cx);
        window.press(if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" }, cx);
        window.press("left", cx);
        for _ in 0..8 { window.press("right", cx); }
        window.press("down", cx);
        window.press("down", cx);
        window.render_frame(cx);
        assert_eq!(window.find(("ocr-note-buffer", id)).focused(), Some(true));
        assert_eq!(view.read(cx).note_selection, 21..21);
    }).unwrap();
}

#[gpui_kit::test]
fn note_down_and_home_reach_wrapped_row_start(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(500.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("word ".repeat(100), cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let boundary = {
            let layout = view.read(cx).note_layout.borrow();
            let line = &layout.as_ref().unwrap().line_layouts()[0];
            let b = line.wrap_boundaries()[0];
            line.runs()[b.run_ix].glyphs[b.glyph_ix].index
        };
        window.click(("ocr-note-buffer", id), cx);
        window.press(if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" }, cx);
        window.press("left", cx);
        window.press("down", cx);
        assert_eq!(view.read(cx).note_selection, boundary..boundary);
        window.press("right", cx);
        window.press("home", cx);
        window.render_frame(cx);
        assert_eq!(window.find(("ocr-note-buffer", id)).focused(), Some(true));
        assert_eq!(view.read(cx).note_selection, boundary..boundary);
    }).unwrap();
}

#[gpui_kit::test]
fn note_left_into_wrapped_boundary_keeps_next_row(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(500.), px(900.)));
    view.update(cx, |v, cx| v.set_note_text("word ".repeat(100), cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let boundary = { let v = view.read(cx); let layout = v.note_layout.borrow(); let line = &layout.as_ref().unwrap().line_layouts()[0]; let b = line.wrap_boundaries()[0]; line.runs()[b.run_ix].glyphs[b.glyph_ix].index };
        window.click(("ocr-note-buffer", id), cx);
        view.update(cx, |v, _| { v.note_selection = boundary + 1..boundary + 1; v.note_row = Some(1); });
        window.press("left", cx);
        window.render_frame(cx);
        assert_eq!(window.find(("ocr-note-buffer", id)).focused(), Some(true));
        assert_eq!(view.read(cx).note_selection, boundary..boundary);
        assert_eq!(view.read(cx).note_row, Some(1));
        window.press("down", cx);
        assert!(view.read(cx).note_selection.start > boundary);
    }).unwrap();
}

#[gpui_kit::test]
fn note_click_right_half_selects_next_boundary(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |v, cx| v.set_note_text("abc", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let buffer = window.find(("ocr-note-buffer", id));
        let (a, b, height) = { let v = view.read(cx); let layout = v.note_layout.borrow(); let l = layout.as_ref().unwrap(); (l.position_for_index(0).unwrap(), l.position_for_index(1).unwrap(), l.line_height()) };
        window.click_at(("ocr-note-buffer", id), point(a.x - buffer.bounds().origin.x + (b.x-a.x)*0.75, a.y - buffer.bounds().origin.y + height/2.), cx);
        window.render_frame(cx);
        assert_eq!(window.find(("ocr-note-buffer", id)).focused(), Some(true));
        assert_eq!(view.read(cx).note_selection, 1..1);
    }).unwrap();
}

#[gpui_kit::test]
fn note_navigation_ends_marked_composition_before_edit(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    view.update(cx, |v, cx| v.set_note_text("abc", cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click(("ocr-note-buffer", id), cx);
        let bounds = window.find(("ocr-note-buffer", id)).bounds();
        { let mut input = TestInput::new(ElementInputHandler::new(bounds, view.clone()), window); input.compose_text(Some(1..2), "XY", Some(2..2), cx); }
        window.press("left", cx);
        window.press("backspace", cx);
        window.render_frame(cx);
        assert_eq!(window.find(("ocr-note-buffer", id)).focused(), Some(true));
        assert_eq!(view.read(cx).selected_bill().unwrap().note(), "aYc");
    }).unwrap();
}

#[gpui_kit::test]
fn note_selection_geometry_covers_wrapped_boundary_and_newline(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(500.), px(900.)));
    let text = format!("{}\nend", "word ".repeat(30));
    view.update(cx, |view, cx| view.set_note_text(text.clone(), cx));
    let id = view.read_with(cx, |v, _| v.selected_bill_id().unwrap().raw());
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note-buffer", id)).visible());
        let view = view.read(cx);
        let layout = view.note_layout.borrow();
        let layout = layout.as_ref().unwrap();
        let line = &layout.line_layouts()[0];
        let b = line.wrap_boundaries()[0];
        let boundary = line.runs()[b.run_ix].glyphs[b.glyph_ix].index;
        let rows = crate::note_editor::note_rows(layout, &text);
        let bounds = crate::note_editor::note_selection_bounds(layout, &rows, boundary - 1..boundary + 1);
        assert_eq!(bounds.len(), 2);
        assert!(bounds.iter().all(|b| b.size.width > px(0.)));
        assert!(bounds[1].top() > bounds[0].top());
        let caret = crate::note_editor::note_position(layout, &rows, boundary, Some(1)).unwrap();
        assert_eq!(caret.y, bounds[1].top());
        let newline = text.find('\n').unwrap();
        let bounds = crate::note_editor::note_selection_bounds(layout, &rows, newline..newline + 1);
        assert_eq!(bounds.len(), 1);
        assert!(bounds[0].size.width > px(0.));
    }).unwrap();
}
