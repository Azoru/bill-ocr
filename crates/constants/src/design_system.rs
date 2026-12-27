use gpui_kit::{px, Styled, SharedString, FontWeight, Pixels};

pub const DEFAULT_WINDOWS_WIDTH: Pixels = px(1280.);
pub const DEFAULT_WINDOWS_HEIGHT: Pixels = px(1024.);

//====================================== COMPONENT_SIZE ======================================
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
            ComponentSize::Xs => 24.0,
            ComponentSize::Sm => 28.0,
            ComponentSize::Md => 32.0,
            ComponentSize::Lg => 36.0,
        }
    }

    pub const fn padding_x_f32(self) -> f32 {
        match self {
            ComponentSize::Xs => 8.0,
            ComponentSize::Sm => 10.0,
            ComponentSize::Md => 12.0,
            ComponentSize::Lg => 16.0,
        }
    }

    pub const fn gap_f32(self) -> f32 {
        match self {
            ComponentSize::Xs => 4.0,
            ComponentSize::Sm => 6.0,
            ComponentSize::Md => 8.0,
            ComponentSize::Lg => 8.0,
        }
    }

    pub const fn icon_f32(self) -> f32 {
        match self {
            ComponentSize::Xs => 12.0,
            ComponentSize::Sm => 14.0,
            ComponentSize::Md => 16.0,
            ComponentSize::Lg => 18.0,
        }
    }

    pub fn height(self) -> Pixels { px(self.height_f32()) }
    pub fn padding_x(self) -> Pixels { px(self.padding_x_f32()) }
    pub fn gap(self) -> Pixels { px(self.gap_f32()) }
    pub fn icon_size(self) -> Pixels { px(self.icon_f32()) }
}

/// Extension trait để chain trực tiếp kích thước component lên `div()` và element `Styled`
pub trait ComponentSizeExt: Styled + Sized {
    /// Áp dụng động theo enum `ComponentSize`
    fn component_size(self, size: ComponentSize) -> Self {
        self.h(size.height())
            .px(size.padding_x())
            .gap(size.gap())
    }

    /// xs • height: 24px, px: 8px, gap: 4px (badges, compact tags)
    fn size_xs(self) -> Self {
        self.component_size(ComponentSize::Xs)
    }

    /// sm • height: 28px, px: 10px, gap: 6px (toolbar/secondary actions)
    fn size_sm(self) -> Self {
        self.component_size(ComponentSize::Sm)
    }

    /// md • height: 32px, px: 12px, gap: 8px (default buttons, inputs, selects)
    fn size_md(self) -> Self {
        self.component_size(ComponentSize::Md)
    }

    /// lg • height: 36px, px: 16px, gap: 8px (featured CTAs, search bars)
    fn size_lg(self) -> Self {
        self.component_size(ComponentSize::Lg)
    }

    /// Helper riêng cho icon vuông (chỉ set `size` bằng `icon_size`)
    fn icon_box_size(self, size: ComponentSize) -> Self {
        self.size(size.icon_size())
    }
}

impl<T: Styled> ComponentSizeExt for T {}

//====================================== ICON/LOGO SIZE ======================================
pub trait IconSizeExt: Styled + Sized {
    /// 12px — badge, status dot nhỏ
    fn icon_xs(self) -> Self {
        self.size(px(12.0))
    }

    /// 14px — toolbar phụ
    fn icon_sm(self) -> Self {
        self.size(px(14.0))
    }

    /// 16px — button mặc định, nav item, icon bên trong logo vuông 24x24
    fn icon_md(self) -> Self {
        self.size(px(16.0))
    }

    /// 20px — icon nhấn mạnh / empty state nhỏ
    fn icon_lg(self) -> Self {
        self.size(px(20.0))
    }

    /// 24px — app logo container trong titlebar
    fn logo_sm(self) -> Self {
        self.size(px(24.0))
    }

    /// 32px — app logo ở màn hình Splash / About / Settings
    fn logo_md(self) -> Self {
        self.size(px(32.0))
    }
}

impl<T: Styled> IconSizeExt for T {}

//====================================== TYPOGRAPHY ======================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppFontFamily {
    UI,
    Code
}

impl AppFontFamily {
    pub const fn as_str(self) -> &'static str {
        match self {
            AppFontFamily::UI => "Inter",
            AppFontFamily::Code => "JetBrains Mono",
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

pub mod typography {
    use super::*;

    /// UI • 600 • 22px / 28px (letter-spacing: -0.3px)
    pub fn headline_lg<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::UI)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(22.0))
            .line_height(px(28.0))
    }

    /// UI • 600 • 16px / 22px (letter-spacing: -0.15px)
    pub fn headline_md<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::UI)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(16.0))
            .line_height(px(22.0))
    }

    /// Geist • 600 • 14px / 20px (letter-spacing: 0px)
    pub fn title_sm<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::UI)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(14.0))
            .line_height(px(20.0))
    }

    /// UI • 400 • 13px / 20px (letter-spacing: 0px)
    pub fn body_md<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::UI)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(13.0))
            .line_height(px(20.0))
    }

    /// UI • 400 • 12px / 16px (letter-spacing: 0px)
    pub fn body_sm<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::UI)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(12.0))
            .line_height(px(16.0))
    }

    /// UI • 500 • 13px / 18px (letter-spacing: 0px)
    pub fn label_lg<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::UI)
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(13.0))
            .line_height(px(18.0))
    }

    /// UI • 500 • 12px / 14px (letter-spacing: 0.2px)
    pub fn label_sm<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::UI)
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.0))
            .line_height(px(14.0))
    }

    /// JetBrains Mono • 400 • 12px / 19px (letter-spacing: 0px)
    pub fn mono_md<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Code)
            .font_weight(FontWeight::NORMAL)
            .text_size(px(12.0))
            .line_height(px(19.0))
    }

    /// JetBrains mono • 500 • 12px / 16px (letter-spacing: 0px)
    pub fn mono_sm<T: Styled>(el: T) -> T {
        el.font_family(AppFontFamily::Code)
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(12.0))
            .line_height(px(16.0))
    }
}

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

//====================================== SPACING ======================================
pub mod spacing {
    use super::*;

    pub const GUTTER_XS: f32 = 4.0;
    pub const GUTTER_SM: f32 = 8.0;
    pub const GUTTER_MD: f32 = 12.0;
    pub const GUTTER_LG: f32 = 16.0;
    pub const PANE_PADDING: f32 = 16.0;
    pub const GUTTER_XL: f32 = 24.0;

    // Helper trả về `Pixels` để dùng trực tiếp trong `.gap(...)`, `.p(...)`, `.px(...)`, `.py(...)`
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

/// Extension trait để chain trực tiếp các token spacing lên `div()` và element `Styled`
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

//====================================== RADIUS ======================================
pub trait RadiusExt: Styled + Sized {
    /// xs • 4px
    fn app_rounded_xs(self) -> Self {
        self.rounded(px(4.0))
    }

    /// sm • 6px (buttons, inputs, segmented controls)
    fn app_rounded_sm(self) -> Self {
        self.rounded(px(6.0))
    }

    /// DEFAULT • 8px (document cards, output panels)
    fn app_rounded_default(self) -> Self {
        self.rounded(px(8.0))
    }

    /// md • 10px (outer window rounding)
    fn app_rounded_md(self) -> Self {
        self.rounded(px(10.0))
    }

    /// lg • 12px
    fn app_rounded_lg(self) -> Self {
        self.rounded(px(12.0))
    }

    /// full • 9999px (status pills, avatars, dots)
    fn app_rounded_full(self) -> Self {
        self.rounded(px(9999.0))
    }
}

impl<T: Styled> RadiusExt for T {}
