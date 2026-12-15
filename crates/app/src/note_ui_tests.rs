use crate::shell::{AppScreen, AppShell, open_app_window};
use gpui_kit::base::Root;
use gpui_kit::test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    App, AppContext as _, MouseButton, TestAppContext, Window, init, px, size,
};

fn click_labeled(window: &mut Window, label: &str, cx: &mut App) {
    let pos = window.find_by_label(label).bounds().center();
    window.pointer_move(pos, None, cx);
    window.pointer_down(pos, MouseButton::Left, cx);
    window.pointer_up(pos, MouseButton::Left, cx);
}

fn open_shell(cx: &mut TestAppContext) -> (gpui_kit::AnyWindowHandle, gpui_kit::Entity<AppShell>) {
    cx.update(|cx| {
        init(cx);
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

#[gpui_kit::test]
fn note_editor_on_ocr_not_on_history(cx: &mut TestAppContext) {
    let (handle, view) = open_shell(cx);
    cx.simulate_window_resize(handle, size(px(1200.), px(800.)));
    view.update(cx, |shell, cx| {
        shell.ocr_view().update(cx, |ocr, cx| {
            ocr.set_note_text("ghi chú", cx);
        });
    });
    let bill_id = view.read_with(cx, |shell, cx| {
        shell
            .ocr_view()
            .read(cx)
            .selected_bill_id()
            .unwrap()
            .raw()
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find(("ocr-note", bill_id)).visible());
        assert!(window.find("ocr-preview-pane").visible());
        click_labeled(window, "Lịch sử", cx);
        window.render_frame(cx);
    })
    .unwrap();
    view.read_with(cx, |shell, _| {
        assert_eq!(shell.screen(), AppScreen::History);
    });
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("screen-history").visible());
        assert!(window.try_find("ocr-note-toolbar").is_none());
        assert!(window.try_find(("ocr-note", 0u64)).is_none());
    })
    .unwrap();
}
