use gpui_kit::base::Root;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AppContext as _, TestAppContext, WindowOptions, init, open_window, px, size};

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
