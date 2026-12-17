mod rte_model;
mod rte_view;

#[cfg(test)]
mod rte_tests;
#[cfg(test)]
mod tests;

pub use rte_model::{
    BlockMark, HEADING_SIZE_RATIO, InlineMark, ListKind, RteCommand, RteDecorations, StickyStyle,
    char_len, clamp_chars, insert_chars,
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

impl IconButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self(Button::new(id))
    }
    pub fn role(self, role: impl Into<RoleOverride>) -> Self {
        Self(self.0.role(role))
    }
    pub fn outline(self) -> Self {
        Self(self.0.outline())
    }
    pub fn rounded(self, rounded: impl Into<ButtonRounded>) -> Self {
        Self(self.0.rounded(rounded))
    }
    pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self {
        Self(self.0.accessibility_id(id))
    }
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self {
        Self(self.0.accessibility_label(label))
    }
    pub fn icon(self, icon: Icon) -> Self {
        Self(self.0.icon(icon))
    }
    pub fn tooltip(self, tooltip: impl Into<SharedString>) -> Self {
        Self(self.0.tooltip(tooltip))
    }
    pub fn tooltip_placement(self, placement: Placement) -> Self {
        Self(self.0.tooltip_placement(placement))
    }
    pub fn tooltip_show_delay(self, delay: Duration) -> Self {
        Self(self.0.tooltip_show_delay(delay))
    }
    pub fn tooltip_with_action(
        self,
        tooltip: impl Into<SharedString>,
        action: &dyn Action,
        context: Option<&str>,
    ) -> Self {
        Self(self.0.tooltip_with_action(tooltip, action, context))
    }
    pub fn loading(self, loading: bool) -> Self {
        Self(self.0.loading(loading))
    }
    pub fn compact(self) -> Self {
        Self(self.0.compact())
    }
    pub fn on_click(self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_click(handler))
    }
    pub fn on_hover(self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_hover(handler))
    }
    pub fn loading_icon(self, icon: impl Into<Icon>) -> Self {
        Self(self.0.loading_icon(icon))
    }
    pub fn track_focus(self, focus: &FocusHandle) -> Self {
        Self(self.0.track_focus(focus))
    }
    pub fn aria_expanded(self, expanded: bool) -> Self {
        Self(self.0.aria_expanded(expanded))
    }
    pub fn aria_selected(self, selected: bool) -> Self {
        Self(self.0.aria_selected(selected))
    }
    pub fn tab_index(self, index: isize) -> Self {
        Self(self.0.tab_index(index))
    }
    pub fn tab_stop(self, stop: bool) -> Self {
        Self(self.0.tab_stop(stop))
    }
    pub fn active(self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        Self(self.0.active(f))
    }
    pub fn dropdown_caret(self, caret: bool) -> Self {
        Self(self.0.dropdown_caret(caret))
    }
    pub fn toggled(self, toggled: bool) -> Self {
        Self(self.0.toggled(toggled))
    }
}

impl Disableable for IconButton {
    fn disabled(self, disabled: bool) -> Self {
        Self(self.0.disabled(disabled))
    }
}
impl FocusableExt for IconButton {
    fn focus_ring(self, enabled: bool) -> Self {
        Self(self.0.focus_ring(enabled))
    }
    fn is_focus_ring_enabled(&self) -> bool {
        self.0.is_focus_ring_enabled()
    }
}
impl Selectable for IconButton {
    fn selected(self, selected: bool) -> Self {
        Self(self.0.selected(selected))
    }
    fn is_selected(&self) -> bool {
        self.0.is_selected()
    }
    fn open(self, open: bool) -> Self {
        Self(self.0.open(open))
    }
    fn is_open(&self) -> bool {
        self.0.is_open()
    }
}
impl Sizable for IconButton {
    fn with_size(self, size: impl Into<Size>) -> Self {
        Self(self.0.with_size(size))
    }
    fn prepare_for_toolbar(self) -> Self {
        Self(self.0.prepare_for_toolbar())
    }
}
impl ButtonVariants for IconButton {
    fn with_variant(self, variant: ButtonVariant) -> Self {
        Self(self.0.with_variant(variant))
    }
}
impl Styled for IconButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}
impl InteractiveElement for IconButton {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.0.interactivity()
    }
}
impl DropdownMenu for IconButton {}
impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}
impl From<IconButton> for AnyElement {
    fn from(button: IconButton) -> Self {
        button.into_any_element()
    }
}
