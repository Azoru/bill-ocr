use app_assets::AppAssets;
use gpui_kit::component::{Theme, ThemeConfig, ThemeMode};
use gpui_kit::{App, Global, Result, Window, WindowAppearance};
use serde::{Deserialize, Serialize};
use std::rc::Rc;

/// Theme preference selected by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePreference {
    /// Always use the light theme.
    Light,
    /// Always use the dark theme.
    Dark,
    /// Follow the appearance of the current window.
    System,
}

/// Theme configurations loaded from the embedded application ThemeSet.
pub struct ThemeSettings {
    light: Rc<ThemeConfig>,
    dark: Rc<ThemeConfig>,
    preference: ThemePreference,
    active: ThemeMode,
}

impl Global for ThemeSettings {}

impl ThemeSettings {
    fn from_assets() -> Result<Self> {
        let theme_set = AppAssets::load_themes()?;
        let themes = theme_set.themes;
        let light = themes
            .iter()
            .find(|theme| theme.mode == ThemeMode::Light)
            .cloned()
            .map(Rc::new)
            .ok_or_else(|| anyhow::anyhow!("embedded theme set has no light theme"))?;
        let dark = themes
            .iter()
            .find(|theme| theme.mode == ThemeMode::Dark)
            .cloned()
            .map(Rc::new)
            .ok_or_else(|| anyhow::anyhow!("embedded theme set has no dark theme"))?;

        Ok(Self {
            light,
            dark,
            preference: ThemePreference::System,
            active: ThemeMode::Light,
        })
    }

    fn config(&self, mode: ThemeMode) -> Rc<ThemeConfig> {
        match mode {
            ThemeMode::Light => self.light.clone(),
            ThemeMode::Dark => self.dark.clone(),
        }
    }

    fn apply(&mut self, mode: ThemeMode, cx: &mut App) {
        let config = self.config(mode);
        Theme::update(cx, |theme| theme.apply_config(&config));
        self.active = mode;
    }

    /// Returns the currently active theme mode.
    pub fn mode(&self) -> ThemeMode {
        self.active
    }

    /// Returns the selected theme preference.
    pub fn preference(&self) -> ThemePreference {
        self.preference
    }

    fn set_preference(&mut self, preference: ThemePreference) {
        self.preference = preference;
    }
}

/// Loads the embedded application themes and follows the current window appearance.
pub fn init(cx: &mut App) -> Result<()> {
    let mut settings = ThemeSettings::from_assets()?;
    settings.apply(ThemeMode::Light, cx);
    cx.set_global(settings);
    Ok(())
}

/// Applies a previously embedded application theme mode at runtime.
pub fn set_mode(mode: ThemeMode, cx: &mut App) -> Result<()> {
    let config = cx
        .try_global::<ThemeSettings>()
        .ok_or_else(|| anyhow::anyhow!("theme settings are not initialized"))?
        .config(mode);
    Theme::update(cx, |theme| theme.apply_config(&config));
    cx.global_mut::<ThemeSettings>().active = mode;
    Ok(())
}

fn resolve_mode(preference: ThemePreference, appearance: WindowAppearance) -> ThemeMode {
    match preference {
        ThemePreference::Light => ThemeMode::Light,
        ThemePreference::Dark => ThemeMode::Dark,
        ThemePreference::System => appearance.into(),
    }
}

/// Applies a user theme preference using the supplied window appearance.
pub fn set_preference(
    preference: ThemePreference,
    appearance: WindowAppearance,
    cx: &mut App,
) -> Result<()> {
    let mode = resolve_mode(preference, appearance);
    let config = cx
        .try_global::<ThemeSettings>()
        .ok_or_else(|| anyhow::anyhow!("theme settings are not initialized"))?
        .config(mode);
    Theme::update(cx, |theme| theme.apply_config(&config));
    let settings = cx.global_mut::<ThemeSettings>();
    settings.set_preference(preference);
    settings.active = mode;
    Ok(())
}

/// Applies the system appearance when the current preference is `System`.
pub fn apply_window_appearance(window: &Window, cx: &mut App) -> Result<()> {
    let preference = cx
        .try_global::<ThemeSettings>()
        .ok_or_else(|| anyhow::anyhow!("theme settings are not initialized"))?
        .preference();
    if preference == ThemePreference::System {
        set_preference(preference, window.appearance(), cx)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{ThemePreference, resolve_mode};
    use gpui_kit::{WindowAppearance, component::ThemeMode};

    #[test]
    fn explicit_theme_preferences_ignore_window_appearance() {
        assert_eq!(
            resolve_mode(ThemePreference::Light, WindowAppearance::Dark),
            ThemeMode::Light
        );
        assert_eq!(
            resolve_mode(ThemePreference::Dark, WindowAppearance::Light),
            ThemeMode::Dark
        );
    }

    #[test]
    fn system_theme_preference_follows_light_and_dark_appearances() {
        assert_eq!(
            resolve_mode(ThemePreference::System, WindowAppearance::Light),
            ThemeMode::Light
        );
        assert_eq!(
            resolve_mode(ThemePreference::System, WindowAppearance::VibrantLight),
            ThemeMode::Light
        );
        assert_eq!(
            resolve_mode(ThemePreference::System, WindowAppearance::Dark),
            ThemeMode::Dark
        );
        assert_eq!(
            resolve_mode(ThemePreference::System, WindowAppearance::VibrantDark),
            ThemeMode::Dark
        );
    }
}
