use crate::theme::ThemeSettings;
use gpui_kit::{App, Global, Result};

pub struct AppSettings {
    theme_settings: ThemeSettings,
}

impl AppSettings {
    pub fn new(cx: &mut App) -> Result<Self> {
        Ok(Self {
            theme_settings: ThemeSettings::new(cx)?,
        })
    }
}

// impl Default for AppSettings {
//     fn default() -> Self {
//         Self::new()
//     }
// }

impl Global for AppSettings {}
