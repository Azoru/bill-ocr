use gpui_kit::{Pixels, px};

/// Stable identifiers for application panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum AppPanel {
    /// Navigation tabs pane.
    Tabs = 0,
    /// Bill/document pane.
    Bill = 1,
    /// Document preview pane.
    Preview = 2,
}

impl AppPanel {
    /// Returns the index used by the existing pane-size state.
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Canonical application layout dimensions, re-exported for layout consumers.
pub use crate::design_system::app_layout;

/// Legacy tabs pane index retained during migration.
pub const TABS: usize = AppPanel::Tabs.index();
/// Legacy tabs pane minimum width retained during migration.
pub const TABS_MIN_WIDTH: Pixels = px(30.);
/// Legacy tabs pane maximum width retained during migration.
pub const TABS_MAX_WIDTH: Pixels = px(300.);
/// Legacy bill pane index retained during migration.
pub const BILL: usize = AppPanel::Bill.index();
/// Legacy preview pane index retained during migration.
pub const PREVIEW: usize = AppPanel::Preview.index();
