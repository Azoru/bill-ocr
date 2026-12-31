/// Top-level screen displayed in the application shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum AppScreen {
    /// OCR workspace with preview and extracted output.
    #[default]
    Workspace,
    /// Previously processed documents.
    History,
    /// Application preferences.
    Settings,
}
