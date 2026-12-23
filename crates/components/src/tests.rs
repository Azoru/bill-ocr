//! Module `tests` của crate `components`, chứa các kiểu và hàm phục vụ capability tương ứng. Crate liên quan: `components`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{cell::Cell, rc::Rc};

use gpui_kit::component::{Disableable as _, Icon, IconName, button::ButtonVariants as _};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext as _, Context, IntoElement, ParentElement as _, Render, TestAppContext, Window,
    WindowOptions, div, init, open_window,
};

use crate::IconButton;

// Kiểu `Harness` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Harness` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct Harness(Rc<Cell<usize>>);
// Khối `impl` liên kết hành vi của `Harness` với các trait hoặc method được khai báo bên trong.
impl Render for Harness {
    // Hàm `render` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `render` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `icon_buttons_expose_tooltip_name_and_activate_only_when_enabled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `icon_buttons_expose_tooltip_name_and_activate_only_when_enabled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn icon_buttons_expose_tooltip_name_and_activate_only_when_enabled(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    cx.update(init);
    let window_clicks = clicks.clone();
    drop(cx.update(|cx: &mut App| {
        open_window(WindowOptions::default(), cx, move |_, cx| {
            cx.new(|_| Harness(window_clicks))
        })
    }));
    cx.run_until_parked();
    let handle = cx.update(|cx| cx.windows()[0]);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let enabled = window.find("enabled");
        assert!(enabled.visible());
        assert_eq!(enabled.label(), Some("Search"));
        let disabled = window.find("disabled");
        assert_eq!(disabled.label(), Some("Disabled search"));
        assert_eq!(disabled.disabled(), Some(true));
        window.click("enabled", cx);
        assert_eq!(clicks.get(), 1);
        window.click("disabled", cx);
        assert_eq!(clicks.get(), 1);
    })
    .unwrap();
}
