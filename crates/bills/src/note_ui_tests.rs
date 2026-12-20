use gpui_kit::base::Root;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AppContext as _, TestAppContext, WindowOptions, init, open_window, px, size};

use crate::bill_view::BillView;
use crate::note::{ListKind, note_char_len};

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
fn note_on_ocr_with_count_and_toolbar(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(1200.), px(900.)));
    view.update(cx, |view, cx| view.set_note_text("hello", cx));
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
fn carousel_slots_are_equal_and_controls_change_selected_bill(cx: &mut TestAppContext) {
    let (handle, view) = open_bill_view(cx);
    cx.simulate_window_resize(handle, size(px(1200.), px(900.)));
    view.update(cx, |view, cx| {
        view.open_paths(
            [
                std::path::PathBuf::from("a.jpg"),
                std::path::PathBuf::from("b.png"),
                std::path::PathBuf::from("c.jpeg"),
            ],
            cx,
        );
        let first = view.workspace().current_session().bills()[0].id();
        view.select_bill_for_test(first, cx);
    });

    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        for id in [
            "ocr-carousel",
            "ocr-carousel-previous-slot",
            "ocr-carousel-content-slot",
            "ocr-carousel-next-slot",
        ] {
            assert!(window.find(id).visible(), "missing visible element {id}");
        }
        let previous = window.find("ocr-carousel-previous-slot").bounds();
        let content = window.find("ocr-carousel-content-slot").bounds();
        let next = window.find("ocr-carousel-next-slot").bounds();
        assert!((previous.size.width - content.size.width).abs() <= px(1.));
        assert!((content.size.width - next.size.width).abs() <= px(1.));
        assert!(window.find_by_label("Previous slide").disabled() == Some(true));
        assert_ne!(window.find_by_label("Next slide").disabled(), Some(true));

        let next_id = view.read(cx).carousel_control_id("next");
        let next_control = window.find(next_id.clone());
        println!(
            "next control visible={:?} bounds={:?}",
            next_control.visible(),
            next_control.bounds()
        );
        window.click(next_id, cx);
        window.render_frame(cx);
        assert_eq!(view.read(cx).selected_bill_id().unwrap().raw(), 2);
        assert_ne!(
            window.find_by_label("Previous slide").disabled(),
            Some(true)
        );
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
