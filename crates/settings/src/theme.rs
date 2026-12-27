use std::rc::Rc;
use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeConfig};
use app_assets::AppAssets;

pub struct ThemeSettings {
    themes: Vec<Rc<ThemeConfig>>,
    active: usize,
}

impl ThemeSettings {
    pub fn new(cx: &mut App) -> Self {
        let themes = AppAssets::load_themes();
        if themes.is_empty() {
            panic!("No themes loaded");
        }

        let settings = Self {
            themes: themes.into_iter().map(|config| Rc::new(config)).collect(),
            active: 1, // Todo: load active theme from disk
        };

        settings.apply(cx);
        settings
    }

    pub fn apply(&self, cx: &mut App) {
        Theme::global_mut(cx).apply_config(&self.themes[self.active]);
    }
}