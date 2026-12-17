use std::{cell::Cell, rc::Rc};

use gpui_kit::component::{Disableable as _, Icon, IconName, button::ButtonVariants as _};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext as _, Context, IntoElement, ParentElement as _, Render, TestAppContext, Window,
    WindowOptions, div, init, open_window,
};

use crate::IconButton;

struct Harness(Rc<Cell<usize>>);
impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.0.clone();
        let disabled_clicks = self.0.clone();
        div()
            .child(
                IconButton::new("enabled")
                    .ghost()
                    .icon(Icon::new(IconName::Search))
                    .tooltip("Search")
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            )
            .child(
                IconButton::new("disabled")
                    .primary()
                    .icon(Icon::new(IconName::Search))
                    .tooltip("Disabled search")
                    .disabled(true)
                    .on_click(move |_, _, _| disabled_clicks.set(disabled_clicks.get() + 1)),
            )
    }
}

#[gpui_kit::test]
fn icon_buttons_expose_tooltip_name_and_activate_only_when_enabled(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    cx.update(init);
    let window_clicks = clicks.clone();
    let _ = cx.update(|cx: &mut App| {
        open_window(WindowOptions::default(), cx, move |_, cx| {
            cx.new(|_| Harness(window_clicks))
        })
    });
    cx.run_until_parked();
    let handle = cx.update(|cx| cx.windows()[0]);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let enabled = window.find("enabled");
        assert!(enabled.visible());
        assert_eq!(enabled.label().as_deref(), Some("Search"));
        let disabled = window.find("disabled");
        assert_eq!(disabled.label().as_deref(), Some("Disabled search"));
        assert_eq!(disabled.disabled(), Some(true));
        window.click("enabled", cx);
        assert_eq!(clicks.get(), 1);
        window.click("disabled", cx);
        assert_eq!(clicks.get(), 1);
    })
    .unwrap();
}
