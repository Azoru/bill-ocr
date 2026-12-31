use crate::theme;
use gpui_kit::{App, Global, Result};

pub struct AppSettings;

impl AppSettings {
    pub fn new(cx: &mut App) -> Result<Self> {
        theme::init(cx)?;
        Ok(Self)
    }
}

// impl Default for AppSettings {
//     fn default() -> Self {
//         Self::new()
//     }
// }

impl Global for AppSettings {}
