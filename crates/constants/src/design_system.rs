use gpui_kit::{FontWeight, Pixels, SharedString, Styled, px};

/// Default application window width in pixels.
pub const DEFAULT_WINDOWS_WIDTH: Pixels = px(1280.);
/// Default application window height in pixels.
pub const DEFAULT_WINDOWS_HEIGHT: Pixels = px(1024.);

/// Canonical application layout dimensions.
pub mod app_layout {
    use gpui_kit::{Pixels, px};

    /// Default application window width.
    pub const APP_DEFAULT_WINDOW_WIDTH: Pixels = px(1280.);
    /// Default application window height.
    pub const APP_DEFAULT_WINDOW_HEIGHT: Pixels = px(1024.);
    /// Application title bar height.
    pub const APP_TITLE_BAR_HEIGHT: Pixels = px(40.);
    /// Default padding inside an application pane.
    pub const APP_PANE_PADDING: Pixels = px(16.);
    /// Default expanded sidebar width.
    pub const APP_SIDEBAR_WIDTH: Pixels = px(256.);
    /// Minimum expanded sidebar width.
    pub const APP_SIDEBAR_MIN_WIDTH: Pixels = px(100.);
    /// Width below which the sidebar collapses.
    pub const APP_SIDEBAR_COLLAPSE_THRESHOLD: Pixels = px(110.);
    /// Collapsed sidebar rail width.
    pub const APP_SIDEBAR_COLLAPSED_WIDTH: Pixels = px(56.);
    /// Maximum expanded sidebar width.
    pub const APP_SIDEBAR_MAX_WIDTH: Pixels = px(300.);
    /// Minimum width of each content pane.
    pub const APP_PANE_MIN_WIDTH: Pixels = px(490.);
    /// Minimum width reserved for the tabs pane.
    pub const APP_TABS_MIN_WIDTH: Pixels = px(32.);
    /// Maximum width reserved for the tabs pane.
    pub const APP_TABS_MAX_WIDTH: Pixels = px(300.);
}

/// Canonical control sizes based on the application's 4px grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppControlSize {
    /// Compact control: 24px high.
    Xs,
    /// Small control: 28px high.
    Sm,
    /// Default control: 32px high.
    #[default]
    Md,
    /// Large control: 36px high.
    Lg,
}

impl AppControlSize {
    /// Returns the control height in pixels.
    pub const fn height_f32(self) -> f32 {
        match self {
            Self::Xs => 24.0,
            Self::Sm => 28.0,
            Self::Md => 32.0,
            Self::Lg => 36.0,
        }
    }

    /// Returns the horizontal padding in pixels.
    pub const fn padding_x_f32(self) -> f32 {
        match self {
            Self::Xs => 8.0,
            Self::Sm => 12.0,
            Self::Md => 12.0,
            Self::Lg => 16.0,
        }
    }

    /// Returns the content gap in pixels.
    pub const fn gap_f32(self) -> f32 {
        match self {
            Self::Xs | Self::Sm => 4.0,
            Self::Md | Self::Lg => 8.0,
        }
    }

    /// Returns the recommended icon size in pixels.
    pub const fn icon_f32(self) -> f32 {
        match self {
            Self::Xs => 12.0,
            Self::Sm | Self::Md => 16.0,
            Self::Lg => 20.0,
        }
    }

    /// Returns the control height as GPUI pixels.
    pub fn height(self) -> Pixels {
        px(self.height_f32())
    }

    /// Returns the horizontal padding as GPUI pixels.
    pub fn padding_x(self) -> Pixels {
        px(self.padding_x_f32())
    }

    /// Returns the content gap as GPUI pixels.
    pub fn gap(self) -> Pixels {
        px(self.gap_f32())
    }

    /// Returns the recommended icon size as GPUI pixels.
    pub fn icon_size(self) -> Pixels {
        px(self.icon_f32())
    }
}

/// Extension methods for applying [`AppControlSize`] to styled GPUI elements.
pub trait AppControlSizeExt: Styled + Sized {
    /// Applies height, horizontal padding and content gap for a control size.
    fn app_control_size(self, size: AppControlSize) -> Self {
        self.h(size.height()).px(size.padding_x()).gap(size.gap())
    }

    /// Applies the extra-small control metrics.
    fn app_control_xs(self) -> Self {
        self.app_control_size(AppControlSize::Xs)
    }

    /// Applies the small control metrics.
    fn app_control_sm(self) -> Self {
        self.app_control_size(AppControlSize::Sm)
    }

    /// Applies the medium control metrics.
    fn app_control_md(self) -> Self {
        self.app_control_size(AppControlSize::Md)
    }

    /// Applies the large control metrics.
    fn app_control_lg(self) -> Self {
        self.app_control_size(AppControlSize::Lg)
    }

    /// Applies the recommended square icon size for a control size.
    fn app_control_icon_box(self, size: AppControlSize) -> Self {
        self.size(size.icon_size())
    }
}

impl<T: Styled> AppControlSizeExt for T {}

/// Control sizing API grouped under the `app_` namespace.
pub mod app_sizing {
    pub use super::{AppControlSize, AppControlSizeExt};
}

/// Legacy control size retained for existing consumers during migration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ComponentSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}

impl ComponentSize {
    pub const fn height_f32(self) -> f32 {
        match self {
            Self::Xs => 24.0,
            Self::Sm => 28.0,
            Self::Md => 32.0,
            Self::Lg => 36.0,
        }
    }

    pub const fn padding_x_f32(self) -> f32 {
        match self {
            Self::Xs => 8.0,
            Self::Sm => 10.0,
            Self::Md => 12.0,
            Self::Lg => 16.0,
        }
    }

    pub const fn gap_f32(self) -> f32 {
        match self {
            Self::Xs => 4.0,
            Self::Sm => 6.0,
            Self::Md | Self::Lg => 8.0,
        }
    }

    pub const fn icon_f32(self) -> f32 {
        match self {
            Self::Xs => 12.0,
            Self::Sm => 14.0,
            Self::Md => 16.0,
            Self::Lg => 18.0,
        }
    }

    pub fn height(self) -> Pixels {
        px(self.height_f32())
    }

    pub fn padding_x(self) -> Pixels {
        px(self.padding_x_f32())
    }

    pub fn gap(self) -> Pixels {
        px(self.gap_f32())
    }

    pub fn icon_size(self) -> Pixels {
        px(self.icon_f32())
    }
}

/// Legacy extension methods retained for existing consumers during migration.
pub trait ComponentSizeExt: Styled + Sized {
    fn component_size(self, size: ComponentSize) -> Self {
        self.h(size.height()).px(size.padding_x()).gap(size.gap())
    }

    fn size_xs(self) -> Self {
        self.component_size(ComponentSize::Xs)
    }

    fn size_sm(self) -> Self {
        self.component_size(ComponentSize::Sm)
    }

    fn size_md(self) -> Self {
        self.component_size(ComponentSize::Md)
    }

    fn size_lg(self) -> Self {
        self.component_size(ComponentSize::Lg)
    }

    fn icon_box_size(self, size: ComponentSize) -> Self {
        self.size(size.icon_size())
    }
}

impl<T: Styled> ComponentSizeExt for T {}

/// Canonical icon sizes based on the application's 4px grid.
pub trait AppIconSizeExt: Styled + Sized {
    /// Applies a 12px icon box.
    fn app_icon_xs(self) -> Self {
        self.size(px(12.0))
    }

    /// Applies a 16px icon box.
    fn app_icon_sm(self) -> Self {
        self.size(px(16.0))
    }

    /// Applies a 20px icon box.
    fn app_icon_md(self) -> Self {
        self.size(px(20.0))
    }

    /// Applies a 24px icon box.
    fn app_icon_lg(self) -> Self {
        self.size(px(24.0))
    }
}

impl<T: Styled> AppIconSizeExt for T {}

/// Icon sizing API grouped under the `app_` namespace.
pub mod app_icon {
    pub use super::AppIconSizeExt;
}

/// Canonical logo sizes based on the application's 4px grid.
pub trait AppLogoSizeExt: Styled + Sized {
    /// Applies a 24px logo box.
    fn app_logo_sm(self) -> Self {
        self.size(px(24.0))
    }

    /// Applies a 32px logo box.
    fn app_logo_md(self) -> Self {
        self.size(px(32.0))
    }

    /// Applies a 40px logo box.
    fn app_logo_lg(self) -> Self {
        self.size(px(40.0))
    }
}

impl<T: Styled> AppLogoSizeExt for T {}

/// Logo sizing API grouped under the `app_` namespace.
pub mod app_logo {
    pub use super::AppLogoSizeExt;
}

/// Legacy icon and logo sizing methods retained during migration.
pub trait IconSizeExt: Styled + Sized {
    fn icon_xs(self) -> Self {
        self.size(px(12.0))
    }

    fn icon_sm(self) -> Self {
        self.size(px(14.0))
    }

    fn icon_md(self) -> Self {
        self.size(px(16.0))
    }

    fn icon_lg(self) -> Self {
        self.size(px(20.0))
    }

    fn logo_sm(self) -> Self {
        self.size(px(24.0))
    }

    fn logo_md(self) -> Self {
        self.size(px(32.0))
    }
}

impl<T: Styled> IconSizeExt for T {}

/// Font families used by the application typography tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppFontFamily {
    /// Inter UI font family.
    Ui,
    /// Backward-compatible spelling of [`AppFontFamily::Ui`].
    UI,
    /// JetBrains Mono code font family.
    Code,
}

impl AppFontFamily {
    /// Returns the font family name expected by GPUI.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ui | Self::UI => "Inter",
            Self::Code => "JetBrains Mono",
        }
    }
}

impl From<AppFontFamily> for &'static str {
    fn from(font: AppFontFamily) -> Self {
        font.as_str()
    }
}

impl From<AppFontFamily> for SharedString {
    fn from(font: AppFontFamily) -> Self {
        SharedString::from(font.as_str())
    }
}

/// Typography token functions using the canonical app font and text metrics.
pub mod app_typography {
    use super::{AppFontFamily, FontWeight, Styled, px};

    /// Applies the large headline token: 22px text and 28px line height.
    pub fn headline_lg<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Ui)
            .font_weight(FontWeight::EXTRA_BOLD)
            .text_size(px(22.0))
            .line_height(px(28.0))
    }

    /// Applies the medium headline token: 16px text and 22px line height.
    pub fn headline_md<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Ui)
            .font_weight(FontWeight::EXTRA_BOLD)
            .text_size(px(16.0))
            .line_height(px(22.0))
    }

    /// Applies the small title token: 14px text and 20px line height.
    pub fn title_sm<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Ui)
            .font_weight(FontWeight::BOLD)
            .text_size(px(14.0))
            .line_height(px(20.0))
    }

    /// Applies the medium body token: 13px text and 20px line height.
    pub fn body_md<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Ui)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(13.0))
            .line_height(px(20.0))
    }

    /// Applies the small body token: 12px text and 16px line height.
    pub fn body_sm<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Ui)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(12.0))
            .line_height(px(16.0))
    }

    /// Applies the large label token: 13px text and 18px line height.
    pub fn label_lg<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Ui)
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(13.0))
            .line_height(px(18.0))
    }

    /// Applies the small label token: 12px text and 14px line height.
    pub fn label_sm<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Ui)
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.0))
            .line_height(px(14.0))
    }

    /// Applies the medium monospace token: 12px text and 19px line height.
    pub fn mono_md<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Code)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(12.0))
            .line_height(px(19.0))
    }

    /// Applies the small monospace token: 12px text and 16px line height.
    pub fn mono_sm<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Code)
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.0))
            .line_height(px(16.0))
    }
}

/// Extension methods for applying canonical typography tokens to styled elements.
pub trait AppTypographyExt: Styled + Sized {
    /// Applies the large headline token.
    fn app_headline_lg(self) -> Self {
        app_typography::headline_lg(self)
    }

    /// Applies the medium headline token.
    fn app_headline_md(self) -> Self {
        app_typography::headline_md(self)
    }

    /// Applies the small title token.
    fn app_title_sm(self) -> Self {
        app_typography::title_sm(self)
    }

    /// Applies the medium body token.
    fn app_body_md(self) -> Self {
        app_typography::body_md(self)
    }

    /// Applies the small body token.
    fn app_body_sm(self) -> Self {
        app_typography::body_sm(self)
    }

    /// Applies the large label token.
    fn app_label_lg(self) -> Self {
        app_typography::label_lg(self)
    }

    /// Applies the small label token.
    fn app_label_sm(self) -> Self {
        app_typography::label_sm(self)
    }

    /// Applies the medium monospace token.
    fn app_mono_md(self) -> Self {
        app_typography::mono_md(self)
    }

    /// Applies the small monospace token.
    fn app_mono_sm(self) -> Self {
        app_typography::mono_sm(self)
    }
}

impl<T: Styled> AppTypographyExt for T {}

/// Legacy typography functions retained as aliases to the canonical tokens.
pub mod typography {
    use super::{Styled, app_typography};

    pub fn headline_lg<T: Styled>(el: T) -> T {
        app_typography::headline_lg(el)
    }

    pub fn headline_md<T: Styled>(el: T) -> T {
        app_typography::headline_md(el)
    }

    pub fn title_sm<T: Styled>(el: T) -> T {
        app_typography::title_sm(el)
    }

    pub fn body_md<T: Styled>(el: T) -> T {
        app_typography::body_md(el)
    }

    pub fn body_sm<T: Styled>(el: T) -> T {
        app_typography::body_sm(el)
    }

    pub fn label_lg<T: Styled>(el: T) -> T {
        app_typography::label_lg(el)
    }

    pub fn label_sm<T: Styled>(el: T) -> T {
        app_typography::label_sm(el)
    }

    pub fn mono_md<T: Styled>(el: T) -> T {
        app_typography::mono_md(el)
    }

    pub fn mono_sm<T: Styled>(el: T) -> T {
        app_typography::mono_sm(el)
    }
}

/// Legacy typography extension methods retained during migration.
pub trait Typography: Styled + Sized {
    fn headline_lg(self) -> Self {
        typography::headline_lg(self)
    }

    fn headline_md(self) -> Self {
        typography::headline_md(self)
    }

    fn title_sm(self) -> Self {
        typography::title_sm(self)
    }

    fn body_md(self) -> Self {
        typography::body_md(self)
    }

    fn body_sm(self) -> Self {
        typography::body_sm(self)
    }

    fn label_lg(self) -> Self {
        typography::label_lg(self)
    }

    fn label_sm(self) -> Self {
        typography::label_sm(self)
    }

    fn mono_md(self) -> Self {
        typography::mono_md(self)
    }

    fn mono_sm(self) -> Self {
        typography::mono_sm(self)
    }
}

impl<T: Styled> Typography for T {}

/// Canonical spacing tokens based on the application's 4px grid.
pub mod app_spacing {
    use gpui_kit::{Pixels, px};

    /// 0px spacing.
    pub const APP_SPACE_0: f32 = 0.0;
    /// 4px spacing.
    pub const APP_SPACE_1: f32 = 4.0;
    /// 8px spacing.
    pub const APP_SPACE_2: f32 = 8.0;
    /// 12px spacing.
    pub const APP_SPACE_3: f32 = 12.0;
    /// 16px spacing.
    pub const APP_SPACE_4: f32 = 16.0;
    /// 20px spacing.
    pub const APP_SPACE_5: f32 = 20.0;
    /// 24px spacing.
    pub const APP_SPACE_6: f32 = 24.0;
    /// 32px spacing.
    pub const APP_SPACE_8: f32 = 32.0;
    /// 40px spacing.
    pub const APP_SPACE_10: f32 = 40.0;
    /// 48px spacing.
    pub const APP_SPACE_12: f32 = 48.0;

    /// Converts a spacing token to GPUI pixels.
    pub fn app_space(value: f32) -> Pixels {
        px(value)
    }

    /// Returns the pane padding token as GPUI pixels.
    pub fn app_pane_padding() -> Pixels {
        px(APP_SPACE_4)
    }
}

/// Extension methods for applying canonical spacing tokens.
pub trait AppSpacingExt: Styled + Sized {
    /// Applies a 4px gap.
    fn app_gap_space_1(self) -> Self {
        self.gap(px(4.0))
    }

    /// Applies an 8px gap.
    fn app_gap_space_2(self) -> Self {
        self.gap(px(8.0))
    }

    /// Applies a 12px gap.
    fn app_gap_space_3(self) -> Self {
        self.gap(px(12.0))
    }

    /// Applies a 16px gap.
    fn app_gap_space_4(self) -> Self {
        self.gap(px(16.0))
    }

    /// Applies 16px padding on every side.
    fn app_pane_padding(self) -> Self {
        self.p(app_spacing::app_pane_padding())
    }
}

impl<T: Styled> AppSpacingExt for T {}

/// Legacy spacing token functions retained during migration.
pub mod spacing {
    use super::Pixels;
    use gpui_kit::px;

    pub const GUTTER_XS: f32 = 4.0;
    pub const GUTTER_SM: f32 = 8.0;
    pub const GUTTER_MD: f32 = 12.0;
    pub const GUTTER_LG: f32 = 16.0;
    pub const PANE_PADDING: f32 = 16.0;
    pub const GUTTER_XL: f32 = 24.0;

    pub fn gutter_xs() -> Pixels {
        px(GUTTER_XS)
    }

    pub fn gutter_sm() -> Pixels {
        px(GUTTER_SM)
    }

    pub fn gutter_md() -> Pixels {
        px(GUTTER_MD)
    }

    pub fn gutter_lg() -> Pixels {
        px(GUTTER_LG)
    }

    pub fn pane_padding() -> Pixels {
        px(PANE_PADDING)
    }

    pub fn gutter_xl() -> Pixels {
        px(GUTTER_XL)
    }
}

/// Legacy spacing extension methods retained during migration.
pub trait SpacingExt: Styled + Sized {
    fn gap_gutter_xs(self) -> Self {
        self.gap(spacing::gutter_xs())
    }

    fn gap_gutter_sm(self) -> Self {
        self.gap(spacing::gutter_sm())
    }

    fn gap_gutter_md(self) -> Self {
        self.gap(spacing::gutter_md())
    }

    fn gap_gutter_lg(self) -> Self {
        self.gap(spacing::gutter_lg())
    }

    fn gap_gutter_xl(self) -> Self {
        self.gap(spacing::gutter_xl())
    }

    fn p_pane(self) -> Self {
        self.p(spacing::pane_padding())
    }
}

impl<T: Styled> SpacingExt for T {}

/// Canonical corner radius extension methods based on the 4px grid.
pub trait AppRadiusExt: Styled + Sized {
    /// Applies non-radius.
    fn app_radius_0(self) -> Self {
        self.rounded(px(0.))
    }

    /// Applies a 4px radius.
    fn app_radius_xs(self) -> Self {
        self.rounded(px(4.0))
    }

    /// Applies an 8px radius.
    fn app_radius_sm(self) -> Self {
        self.rounded(px(8.0))
    }

    /// Applies a 12px radius.
    fn app_radius_md(self) -> Self {
        self.rounded(px(12.0))
    }

    /// Applies a 16px radius.
    fn app_radius_lg(self) -> Self {
        self.rounded(px(16.0))
    }

    /// Applies a pill radius.
    fn app_radius_full(self) -> Self {
        self.rounded(px(9999.0))
    }
}

impl<T: Styled> AppRadiusExt for T {}

/// Radius sizing API grouped under the `app_` namespace.
pub mod app_radius {
    pub use super::AppRadiusExt;
}

/// Legacy radius extension methods retained during migration.
pub trait RadiusExt: Styled + Sized {
    fn app_rounded_xs(self) -> Self {
        self.rounded(px(4.0))
    }

    fn app_rounded_sm(self) -> Self {
        self.rounded(px(6.0))
    }

    fn app_rounded_default(self) -> Self {
        self.rounded(px(8.0))
    }

    fn app_rounded_md(self) -> Self {
        self.rounded(px(10.0))
    }

    fn app_rounded_lg(self) -> Self {
        self.rounded(px(12.0))
    }

    fn app_rounded_full(self) -> Self {
        self.rounded(px(9999.0))
    }
}

impl<T: Styled> RadiusExt for T {}

pub use crate::theme::{AppThemeColorRole, app_theme_color};

/// Recommended imports for new application UI code.
pub mod app_prelude {
    pub use super::app_icon;
    pub use super::app_layout;
    pub use super::app_logo;
    pub use super::app_radius;
    pub use super::app_sizing;
    pub use super::app_spacing;
    pub use super::app_typography;
    pub use super::{
        AppControlSize, AppControlSizeExt, AppFontFamily, AppIconSizeExt, AppLogoSizeExt,
        AppRadiusExt, AppSpacingExt, AppTypographyExt,
    };
    pub use super::{AppThemeColorRole, app_theme_color};
}
