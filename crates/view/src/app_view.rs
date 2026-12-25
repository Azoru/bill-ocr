use core::fmt;

use constants::layout;
use gpui_kit::{component::{
    Placement, WindowExt, button::{Button, ButtonVariants}, v_flex, label::Label
}};

use gpui_kit::component::resizable::{
    h_resizable, v_resizable, resizable_panel, resize_handle,
    ResizablePanelGroup, ResizablePanel, ResizableState, ResizablePanelEvent, HandleEdge
};

use tracing::{info};

use gpui_kit::*;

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

        cx.subscribe(
            &state,
            |_, state, event: &ResizablePanelEvent, cx| {
                info!("Nhận event: {}", ResizablePanelEventDisplay(event));
                // info!("Kích thước các panel hiện tại là: {:?}", state.read(cx).sizes());
                info!("Kích thước của tabs là: {:?}", state.read(cx).sizes()[layout::TABS]);
            },
        ).detach(); // buộc phải gọi detach, không gọi thì phải giữ handle trong view, nếu không
                    // task subcribe sẽ huỷ ngay lập tức khi bị drop (hết code block)

        Self { state }
    }
}

impl Render for AppView {

    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        h_resizable("multi-panel")
            .with_state(&self.state)
            .child(
                resizable_panel()
                .size(layout::TABS_MAX_WIDTH)
                .size_range(layout::TABS_MIN_WIDTH..layout::TABS_MAX_WIDTH)
                .child("Left Panel")
            )
            .child(
                resizable_panel()
                .child("Center Panel")
            )
            .child(
                resizable_panel()
                .size(px(250.))
                .child("Right Panel")
            )
        
    }
}

