use app_assets::AppAssets;
use gpui_kit::component::{Theme, ThemeConfig};
use gpui_kit::{App, Result};
use std::rc::Rc;

pub struct ThemeSettings {
    themes: Vec<Rc<ThemeConfig>>,
    active: usize,
}

impl ThemeSettings {
    pub fn new(cx: &mut App) -> Result<Self> {
        let themes = AppAssets::load_themes()?;
        let active = 1.min(themes.len() - 1); // Todo: load active theme from disk
        let settings = Self {
            themes: themes.into_iter().map(Rc::new).collect(),
            active,
        };

        settings.apply(cx);
        Ok(settings)
    }

    pub fn apply(&self, cx: &mut App) {
        Theme::global_mut(cx).apply_config(&self.themes[self.active]);
    }
}
