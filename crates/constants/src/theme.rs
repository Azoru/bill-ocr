use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla};

/// Semantic application color roles whose values come from the active GPUI theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppThemeColorRole {
    /// Background for a successful status.
    StatusSuccessSurface,
    /// Text for a successful status.
    StatusSuccessForeground,
    /// Strong success accent.
    StatusSuccessStrong,
    /// Background for a warning status.
    StatusWarningSurface,
    /// Text for a warning status.
    StatusWarningForeground,
    /// Strong warning accent.
    StatusWarningStrong,
    /// Background for a destructive status.
    StatusDestructiveSurface,
    /// Text for a destructive status.
    StatusDestructiveForeground,
    /// Strong destructive accent.
    StatusDestructiveStrong,
    /// Secondary text.
    MutedText,
    /// Secondary icon accent.
    MutedIcon,
    /// Button hover background.
    ButtonHover,
    /// Button active background.
    ButtonActive,
    /// Switch track background.
    SwitchBackground,
    /// Switch thumb background.
    SwitchThumb,
    /// Slider track background.
    SliderBackground,
    /// Slider thumb background.
    SliderThumb,
    /// Description-list label background.
    DescriptionListBackground,
    /// Progress-bar background.
    ProgressBackground,
}

/// Resolves an application semantic color through the currently active theme.
pub fn app_theme_color(cx: &App, role: AppThemeColorRole) -> Hsla {
    let theme = cx.theme();

    match role {
        AppThemeColorRole::StatusSuccessSurface => theme.success,
        AppThemeColorRole::StatusSuccessForeground => theme.success_foreground,
        AppThemeColorRole::StatusSuccessStrong => theme.chart_bullish,
        AppThemeColorRole::StatusWarningSurface => theme.warning,
        AppThemeColorRole::StatusWarningForeground => theme.warning_foreground,
        AppThemeColorRole::StatusWarningStrong => theme.chart_5,
        AppThemeColorRole::StatusDestructiveSurface => theme.danger,
        AppThemeColorRole::StatusDestructiveForeground => theme.danger_foreground,
        AppThemeColorRole::StatusDestructiveStrong => theme.chart_bearish,
        AppThemeColorRole::MutedText => theme.muted_foreground,
        AppThemeColorRole::MutedIcon => theme.scrollbar_thumb_hover,
        AppThemeColorRole::ButtonHover => theme.button_hover,
        AppThemeColorRole::ButtonActive => theme.button_active,
        AppThemeColorRole::SwitchBackground => theme.switch,
        AppThemeColorRole::SwitchThumb => theme.switch_thumb,
        AppThemeColorRole::SliderBackground => theme.slider_bar,
        AppThemeColorRole::SliderThumb => theme.slider_thumb,
        AppThemeColorRole::DescriptionListBackground => theme.description_list_label,
        AppThemeColorRole::ProgressBackground => theme.progress_bar,
    }
}
