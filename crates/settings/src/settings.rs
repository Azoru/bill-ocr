use gpui_kit::{App, Global};
use crate::theme::ThemeSettings;

pub struct AppSettings {
    theme_settings: ThemeSettings
}

impl AppSettings {
    pub fn new(cx: &mut App) -> Self {
        Self {
            theme_settings: ThemeSettings::new(cx)
        }
    }
}

// impl Default for AppSettings {
//     fn default() -> Self {
//         Self::new()
//     }
// }

impl Global for AppSettings {}