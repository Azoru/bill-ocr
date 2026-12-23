//! Public boundary của crate và nơi re-export các API mà crate khác được phép dùng. Crate liên quan: `components`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
mod rte_model;
// Module `rte_view` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
mod rte_view;

// Module `rte_tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod rte_tests;
// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests;

pub use rte_model::{
    BlockMark, ListKind, RteCommand, RteDecorations, StickyStyle, char_len, clamp_chars,
    insert_chars,
};
pub use rte_view::{RichTextEditor, RichTextEditorEvent};

use std::time::Duration;

use gpui_kit::{
    Action, AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement, Interactivity,
    IntoElement, RenderOnce, SharedString, StyleRefinement, Styled, Window,
    component::{
        Disableable, FocusableExt, Icon, Placement, RoleOverride, Selectable, Sizable, Size,
        button::{Button, ButtonRounded, ButtonVariant, ButtonVariants},
        menu::DropdownMenu,
    },
};

/// An icon-only Button. Its tooltip supplies the accessible name by default.
#[derive(IntoElement)]
pub struct IconButton(Button);

// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl IconButton {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self(Button::new(id))
    }
    /// Hàm `role` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `role` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn role(self, role: impl Into<RoleOverride>) -> Self {
        Self(self.0.role(role))
    }
    /// Hàm `outline` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `outline` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn outline(self) -> Self {
        Self(self.0.outline())
    }
    /// Hàm `rounded` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `rounded` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn rounded(self, rounded: impl Into<ButtonRounded>) -> Self {
        Self(self.0.rounded(rounded))
    }
    /// Hàm `accessibility_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `accessibility_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self {
        Self(self.0.accessibility_id(id))
    }
    /// Hàm `accessibility_label` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `accessibility_label` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self {
        Self(self.0.accessibility_label(label))
    }
    /// Hàm `icon` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `icon` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn icon(self, icon: Icon) -> Self {
        Self(self.0.icon(icon))
    }
    /// Hàm `tooltip` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `tooltip` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn tooltip(self, tooltip: impl Into<SharedString>) -> Self {
        Self(self.0.tooltip(tooltip))
    }
    /// Hàm `tooltip_placement` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `tooltip_placement` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn tooltip_placement(self, placement: Placement) -> Self {
        Self(self.0.tooltip_placement(placement))
    }
    /// Hàm `tooltip_show_delay` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `tooltip_show_delay` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn tooltip_show_delay(self, delay: Duration) -> Self {
        Self(self.0.tooltip_show_delay(delay))
    }
    /// Hàm `tooltip_with_action` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `tooltip_with_action` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn tooltip_with_action(
        self,
        tooltip: impl Into<SharedString>,
        action: &dyn Action,
        context: Option<&str>,
    ) -> Self {
        Self(self.0.tooltip_with_action(tooltip, action, context))
    }
    /// Hàm `loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn loading(self, loading: bool) -> Self {
        Self(self.0.loading(loading))
    }
    /// Hàm `compact` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `compact` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn compact(self) -> Self {
        Self(self.0.compact())
    }
    /// Hàm `on_click` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `on_click` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn on_click(self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_click(handler))
    }
    /// Hàm `on_hover` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `on_hover` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn on_hover(self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_hover(handler))
    }
    /// Hàm `loading_icon` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `loading_icon` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn loading_icon(self, icon: impl Into<Icon>) -> Self {
        Self(self.0.loading_icon(icon))
    }
    /// Hàm `track_focus` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `track_focus` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn track_focus(self, focus: &FocusHandle) -> Self {
        Self(self.0.track_focus(focus))
    }
    /// Hàm `aria_expanded` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `aria_expanded` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn aria_expanded(self, expanded: bool) -> Self {
        Self(self.0.aria_expanded(expanded))
    }
    /// Hàm `aria_selected` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `aria_selected` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn aria_selected(self, selected: bool) -> Self {
        Self(self.0.aria_selected(selected))
    }
    /// Hàm `tab_index` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `tab_index` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn tab_index(self, index: isize) -> Self {
        Self(self.0.tab_index(index))
    }
    /// Hàm `tab_stop` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `tab_stop` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn tab_stop(self, stop: bool) -> Self {
        Self(self.0.tab_stop(stop))
    }
    /// Hàm `active` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `active` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn active(self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        Self(self.0.active(f))
    }
    /// Hàm `dropdown_caret` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `dropdown_caret` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn dropdown_caret(self, caret: bool) -> Self {
        Self(self.0.dropdown_caret(caret))
    }
    /// Hàm `toggled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `toggled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn toggled(self, toggled: bool) -> Self {
        Self(self.0.toggled(toggled))
    }
}

// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl Disableable for IconButton {
    // Hàm `disabled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `disabled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn disabled(self, disabled: bool) -> Self {
        Self(self.0.disabled(disabled))
    }
}
// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl FocusableExt for IconButton {
    // Hàm `focus_ring` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `focus_ring` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn focus_ring(self, enabled: bool) -> Self {
        Self(self.0.focus_ring(enabled))
    }
    // Hàm `is_focus_ring_enabled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `is_focus_ring_enabled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn is_focus_ring_enabled(&self) -> bool {
        self.0.is_focus_ring_enabled()
    }
}
// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl Selectable for IconButton {
    // Hàm `selected` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `selected` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn selected(self, selected: bool) -> Self {
        Self(self.0.selected(selected))
    }
    // Hàm `is_selected` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `is_selected` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn is_selected(&self) -> bool {
        self.0.is_selected()
    }
    // Hàm `open` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `open` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn open(self, open: bool) -> Self {
        Self(self.0.open(open))
    }
    // Hàm `is_open` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `is_open` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn is_open(&self) -> bool {
        self.0.is_open()
    }
}
// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl Sizable for IconButton {
    // Hàm `with_size` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `with_size` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn with_size(self, size: impl Into<Size>) -> Self {
        Self(self.0.with_size(size))
    }
    // Hàm `prepare_for_toolbar` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `prepare_for_toolbar` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn prepare_for_toolbar(self) -> Self {
        Self(self.0.prepare_for_toolbar())
    }
}
// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl ButtonVariants for IconButton {
    // Hàm `with_variant` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `with_variant` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn with_variant(self, variant: ButtonVariant) -> Self {
        Self(self.0.with_variant(variant))
    }
}
// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl Styled for IconButton {
    // Hàm `style` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `style` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}
// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl InteractiveElement for IconButton {
    // Hàm `interactivity` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `interactivity` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn interactivity(&mut self) -> &mut Interactivity {
        self.0.interactivity()
    }
}
// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl DropdownMenu for IconButton {}
// Khối `impl` liên kết hành vi của `IconButton` với các trait hoặc method được khai báo bên trong.
impl RenderOnce for IconButton {
    // Hàm `render` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `render` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}
// Khối `impl` liên kết hành vi của `From` với các trait hoặc method được khai báo bên trong.
impl From<IconButton> for AnyElement {
    // Hàm `from` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `from` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn from(button: IconButton) -> Self {
        button.into_any_element()
    }
}
