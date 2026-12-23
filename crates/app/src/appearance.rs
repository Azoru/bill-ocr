//! Mô hình hóa theme và density, đồng thời tạo các setting field tương ứng trong Settings. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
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

// Khối `impl` liên kết hành vi của `ThemePreference` với các trait hoặc method được khai báo bên trong.
impl ThemePreference {
    /// Hằng `ALL` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    /// Usage: đọc `ALL` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::Auto];

    /// Hàm `value_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `value_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn value_key(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Auto => "auto",
        }
    }

    /// Hàm `label_vi` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `label_vi` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Light => "Sáng",
            Self::Dark => "Tối",
            Self::Auto => "Tự động (hệ thống)",
        }
    }

    /// Hàm `from_value_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `from_value_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn from_value_key(key: &str) -> Self {
        match key {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::Auto,
        }
    }

    /// Hàm `resolved_mode` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `resolved_mode` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Khối `impl` liên kết hành vi của `Density` với các trait hoặc method được khai báo bên trong.
impl Density {
    /// Hằng `ALL` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    /// Usage: đọc `ALL` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub const ALL: [Self; 2] = [Self::Compact, Self::Spacious];

    /// Hàm `value_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `value_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn value_key(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Spacious => "spacious",
        }
    }

    /// Hàm `label_vi` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `label_vi` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Spacious => "Thoáng",
        }
    }

    /// Hàm `from_value_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `from_value_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn from_value_key(key: &str) -> Self {
        match key {
            "compact" => Self::Compact,
            _ => Self::Spacious,
        }
    }

    /// Hàm `size` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `size` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

/// Hàm `appearance` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `appearance` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn appearance(cx: &App) -> AppAppearance {
    let active = crate::settings::AppSettings::global(cx);
    AppAppearance {
        theme: active.theme(),
        density: active.density(),
    }
}

/// Hàm `apply_theme` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `apply_theme` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

/// Hàm `page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::{AppAppearance, Density, ThemePreference};
    use crate::shell::{AppScreen, AppShell, open_app_window};
    use gpui_kit::base::Root;
    use gpui_kit::component::ThemeMode;
    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
    use gpui_kit::{AppContext as _, TestAppContext, WindowAppearance, init, px, size};

    // Hàm `open_shell` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `open_shell` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `open_settings_page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `open_settings_page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `default_density_is_spacious` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `default_density_is_spacious` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn default_density_is_spacious() {
        assert_eq!(Density::default(), Density::Spacious);
        assert_eq!(AppAppearance::default().density, Density::Spacious);
        assert_eq!(Density::default().label_vi(), "Thoáng");
    }

    // Hàm `theme_modes_include_auto_system` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `theme_modes_include_auto_system` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `vietnamese_setting_labels` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `vietnamese_setting_labels` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn vietnamese_setting_labels() {
        assert_eq!(ThemePreference::Light.label_vi(), "Sáng");
        assert_eq!(ThemePreference::Dark.label_vi(), "Tối");
        assert_eq!(Density::Compact.label_vi(), "Compact");
        assert_eq!(Density::Spacious.label_vi(), "Thoáng");
    }

    // Hàm `settings_gear_keeps_one_window_and_shows_theme_density` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `settings_gear_keeps_one_window_and_shows_theme_density` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
