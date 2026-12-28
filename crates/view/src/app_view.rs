use core::fmt;

use constants::layout;
use gpui_kit::component::{
    ActiveTheme, Placement, WindowExt,
    button::{Button, ButtonVariants},
    h_flex,
    label::Label,
    v_flex,
};

use gpui_kit::component::resizable::{
    HandleEdge, ResizablePanel, ResizablePanelEvent, ResizablePanelGroup, ResizableState,
    h_resizable, resizable_panel, resize_handle, v_resizable,
};

use tracing::info;

use gpui_kit::*;

use crate::{navigation_view::NavigationView, titlebar_view::TitleBarView};

pub struct AppView {
    state: Entity<ResizableState>,
}
// pub struct AppView;

struct ResizablePanelEventDisplay<'a>(&'a ResizablePanelEvent);

impl fmt::Display for ResizablePanelEventDisplay<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self.0 {
            ResizablePanelEvent::Resized => "resized event",
        };
        f.write_str(s)
    }
}

impl AppView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let state = cx.new(|_| ResizableState::default());

        info!("Khởi tạo AppView");

        cx.subscribe(&state, |_, state, event: &ResizablePanelEvent, cx| {
            info!("Nhận event: {}", ResizablePanelEventDisplay(event));
            // info!("Kích thước các panel hiện tại là: {:?}", state.read(cx).sizes());
            info!(
                "Kích thước của tabs là: {:?}",
                state.read(cx).sizes()[layout::AppPanel::Tabs.index()]
            );
        })
        .detach(); // buộc phải gọi detach, không gọi thì phải giữ handle trong view, nếu không
        // task subcribe sẽ huỷ ngay lập tức khi bị drop (hết code block)

        Self { state }
    }
}

impl Render for AppView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex_col()
            .justify_start()
            .items_center()
            .child(TitleBarView)
            .child(
                // h_flex()
                //     // .bg(cx.theme().primary)
                //     .size_full()
                //     .child(
                //         NavigationView
                //     )
                //     .child(
                //         div()
                //             .flex_1()
                //             .child("Nội dung chính")
                //     )
                h_resizable("my-layout")
                    .on_resize(|state, window, cx| {
                        // Handle resize event
                        // You can read the panel sizes from the state.
                        let state = state.read(cx);
                        let sizes = state.sizes();
                    })
                    .child(
                        // Use resizable_panel() to create a sized panel.
                        resizable_panel()
                            .size(px(300.))
                            .size_range(px(50.)..px(300.))
                            .child(NavigationView),
                    )
                    .child(
                        // Or you can just add AnyElement without a size.
                        div().child("Center Panel").into_any_element(),
                    )
                    .child(
                        // Or you can just add AnyElement without a size.
                        div().child("Right Panel").into_any_element(),
                    ),
            )
    }
}
