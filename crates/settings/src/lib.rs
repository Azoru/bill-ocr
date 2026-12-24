mod settings;
pub use settings::{AppSettings, SettingsController, ApplySettings, settings_controller, settings_store};
mod settings_store;

#[cfg(test)]
mod tests {
    use super::*;

}
