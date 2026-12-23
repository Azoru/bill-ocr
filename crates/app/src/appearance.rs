use app_assets::IconName;
use gpui_kit::component::{
    Size, Theme, ThemeMode,
    setting::{SettingField, SettingGroup, SettingItem, SettingPage},
};
use gpui_kit::{App, AppContext as _, SharedString, WindowAppearance};
use serde::{Deserialize, Serialize};

use crate::settings::settings_controller;

/// Theme the user picks in Settings (B1). Kit `ThemeMode` is only light/dark;
/// Auto follows the window's system appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    Light,
    Dark,
    #[default]
    Auto,
}

impl ThemePreference {
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::Auto];

    pub fn value_key(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Auto => "auto",
        }
    }

    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Light => "Sáng",
            Self::Dark => "Tối",
            Self::Auto => "Tự động (hệ thống)",
        }
    }

    pub fn from_value_key(key: &str) -> Self {
        match key {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::Auto,
        }
    }

    pub fn resolved_mode(self, appearance: WindowAppearance) -> ThemeMode {
        match self {
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
            Self::Auto => ThemeMode::from(appearance),
        }
    }
}

/// Compact vs thoáng (B2). Default thoáng.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Compact,
    #[default]
    Spacious,
}

impl Density {
    pub const ALL: [Self; 2] = [Self::Compact, Self::Spacious];

    pub fn value_key(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Spacious => "spacious",
        }
    }

    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Spacious => "Thoáng",
        }
    }

    pub fn from_value_key(key: &str) -> Self {
        match key {
            "compact" => Self::Compact,
            _ => Self::Spacious,
        }
    }

    pub fn size(self) -> Size {
        match self {
            Self::Compact => Size::Small,
            Self::Spacious => Size::Medium,
        }
    }
}

/// Read-only appearance projection of the central applied settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AppAppearance {
    pub theme: ThemePreference,
    pub density: Density,
}

pub fn appearance(cx: &App) -> AppAppearance {
    let active = crate::settings::AppSettings::global(cx);
    AppAppearance {
        theme: active.theme(),
        density: active.density(),
    }
}

pub fn apply_theme(cx: &mut App) {
    let pref = appearance(cx).theme;
    match pref {
        ThemePreference::Light => Theme::change(ThemeMode::Light, None, cx),
        ThemePreference::Dark => Theme::change(ThemeMode::Dark, None, cx),
        ThemePreference::Auto => {
            if let Some(handle) = cx.windows().first().copied() {
                let _ = cx.update_window(handle, |_, window, cx| {
                    Theme::change(ThemeMode::from(window.appearance()), Some(window), cx);
                });
            }
        }
    }
}

pub(crate) fn page(cx: &App) -> SettingPage {
    let disabled = settings_controller(cx).read(cx).disabled();
    SettingPage::new("Giao diện")
        .icon(IconName::Cog6Tooth.solid())
        .default_open(true)
        .resettable(false)
        .group(
            SettingGroup::new().title("Chủ đề").item(
                SettingItem::new(
                    "Chủ đề",
                    SettingField::dropdown(
                        ThemePreference::ALL
                            .iter()
                            .map(|value| {
                                (
                                    SharedString::from(value.value_key()),
                                    SharedString::from(value.label_vi()),
                                )
                            })
                            .collect(),
                        |cx| {
                            SharedString::from(
                                settings_controller(cx).read(cx).draft().theme().value_key(),
                            )
                        },
                        |value: SharedString, cx| {
                            settings_controller(cx).update(cx, |this, cx| {
                                this.edit(
                                    |draft| {
                                        draft.set_theme(ThemePreference::from_value_key(&value))
                                    },
                                    cx,
                                )
                            });
                        },
                    ),
                )
                .id("setting-theme")
                .disabled(disabled)
                .keywords(["sáng", "tối", "auto", "hệ thống"]),
            ),
        )
        .group(
            SettingGroup::new().title("Mật độ").item(
                SettingItem::new(
                    "Mật độ",
                    SettingField::dropdown(
                        Density::ALL
                            .iter()
                            .map(|value| {
                                (
                                    SharedString::from(value.value_key()),
                                    SharedString::from(value.label_vi()),
                                )
                            })
                            .collect(),
                        |cx| {
                            SharedString::from(
                                settings_controller(cx)
                                    .read(cx)
                                    .draft()
                                    .density()
                                    .value_key(),
                            )
                        },
                        |value: SharedString, cx| {
                            settings_controller(cx).update(cx, |this, cx| {
                                this.edit(
                                    |draft| draft.set_density(Density::from_value_key(&value)),
                                    cx,
                                )
                            });
                        },
                    ),
                )
                .id("setting-density")
                .disabled(disabled)
                .keywords(["compact", "thoáng"]),
            ),
        )
}

#[cfg(test)]
mod tests {
    use super::{AppAppearance, Density, ThemePreference};
    use crate::shell::{AppScreen, AppShell, open_app_window};
    use gpui_kit::base::Root;
    use gpui_kit::component::ThemeMode;
    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
    use gpui_kit::{AppContext as _, TestAppContext, WindowAppearance, init, px, size};

    fn open_shell(
        cx: &mut TestAppContext,
    ) -> (gpui_kit::AnyWindowHandle, gpui_kit::Entity<AppShell>) {
        cx.update(|cx| {
            init(cx);
        });
        let _ = cx.update(open_app_window);
        cx.run_until_parked();
        let handle = cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
            cx.windows()[0]
        });
        let root = handle.downcast::<Root>().expect("Root là lớp ngoài cùng");
        let view = root
            .read_with(cx, |root, _| {
                root.view()
                    .clone()
                    .downcast::<AppShell>()
                    .expect("AppShell")
            })
            .unwrap();
        (handle, view)
    }

    fn open_settings_page(
        cx: &mut TestAppContext,
    ) -> (gpui_kit::AnyWindowHandle, gpui_kit::Entity<AppShell>) {
        let (handle, view) = open_shell(cx);
        cx.simulate_window_resize(handle, size(px(1200.), px(800.)));
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("app-settings", cx);
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
        (handle, view)
    }

    #[test]
    fn default_density_is_spacious() {
        assert_eq!(Density::default(), Density::Spacious);
        assert_eq!(AppAppearance::default().density, Density::Spacious);
        assert_eq!(Density::default().label_vi(), "Thoáng");
    }

    #[test]
    fn theme_modes_include_auto_system() {
        assert!(ThemePreference::ALL.contains(&ThemePreference::Auto));
        assert_eq!(ThemePreference::Auto.label_vi(), "Tự động (hệ thống)");
        assert_eq!(ThemePreference::Auto.value_key(), "auto");
        assert_eq!(
            ThemePreference::Auto.resolved_mode(WindowAppearance::Light),
            ThemeMode::Light
        );
        assert_eq!(
            ThemePreference::Auto.resolved_mode(WindowAppearance::Dark),
            ThemeMode::Dark
        );
        assert_eq!(
            ThemePreference::Light.resolved_mode(WindowAppearance::Dark),
            ThemeMode::Light
        );
        assert_eq!(
            ThemePreference::Dark.resolved_mode(WindowAppearance::Light),
            ThemeMode::Dark
        );
    }

    #[test]
    fn vietnamese_setting_labels() {
        assert_eq!(ThemePreference::Light.label_vi(), "Sáng");
        assert_eq!(ThemePreference::Dark.label_vi(), "Tối");
        assert_eq!(Density::Compact.label_vi(), "Compact");
        assert_eq!(Density::Spacious.label_vi(), "Thoáng");
    }

    #[gpui_kit::test]
    fn settings_gear_keeps_one_window_and_shows_theme_density(cx: &mut TestAppContext) {
        let (handle, view) = open_settings_page(cx);
        view.read_with(cx, |shell, _| {
            assert_eq!(shell.screen(), AppScreen::Settings);
        });
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find("screen-settings").visible());
            assert!(!window.find_all_by_label("Giao diện").is_empty());
            assert!(!window.find_all_by_label("Chủ đề").is_empty());
            assert!(!window.find_all_by_label("Mật độ").is_empty());
            assert!(window.find_all_by_label("Zoom").is_empty());
            assert!(window.find_all_by_label("Phông chữ").is_empty());
            assert!(window.find_all_by_label("Cỡ chữ").is_empty());
            assert!(window.find_all_by_label("H4").is_empty());
            assert!(window.find_all_by_label("H5").is_empty());
            assert!(window.find_all_by_label("API").is_empty());
        })
        .unwrap();
        cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
            let appearance = super::appearance(cx);
            assert_eq!(appearance.density, Density::Spacious);
            assert_eq!(appearance.theme, ThemePreference::Auto);
        });
    }
}
