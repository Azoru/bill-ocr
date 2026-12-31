mod settings;
mod theme;

pub use settings::AppSettings;
pub use theme::{
    ThemePreference, ThemeSettings, apply_window_appearance, init, set_mode, set_preference,
};
