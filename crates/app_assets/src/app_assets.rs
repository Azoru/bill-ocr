//! Cung cấp AssetSource kết hợp asset của GPUI Kit với file được nhúng từ workspace. Crate liên quan: `app_assets`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use anyhow::{Context, Result};
use gpui_kit::assets::Assets as ComponentAssets;
use gpui_kit::component::ThemeSet;
use gpui_kit::*;
use rust_embed::RustEmbed;
use std::borrow::Cow;

// Kiểu `AppFiles` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `AppFiles` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(RustEmbed)]
#[folder = "$WORKSPACE_ASSETS_DIR"]
#[include = "icons/**/*.svg"]
#[include = "images/**/*.png"]
#[include = "images/**/*.jpg"]
#[include = "images/**/*.jpeg"]
#[include = "fonts/**/*.ttf"]
#[include = "fonts/**/*.otf"]
#[include = "themes/**/*.json"]
struct AppFiles;
/// Kiểu `AppAssets` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `AppAssets` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub struct AppAssets;

impl AppAssets {
    pub fn load_fonts(cx: &mut App) -> Result<()> {
        let fonts: Vec<Cow<'static, [u8]>> = AppFiles::iter()
            .filter(|path| {
                path.starts_with("fonts/") && (path.ends_with(".ttf") || path.ends_with(".otf"))
            })
            .filter_map(|path| AppFiles::get(&path).map(|file| file.data))
            .collect();

        if !fonts.is_empty() {
            cx.text_system().add_fonts(fonts)?;
        }

        Ok(())
    }

    pub fn load_themes() -> Result<ThemeSet> {
        const THEME_PATH: &str = "themes/app.json";

        let file = AppFiles::get(THEME_PATH)
            .with_context(|| format!("theme asset not found: {THEME_PATH}"))?;
        let theme_set = serde_json::from_slice::<ThemeSet>(&file.data)
            .with_context(|| format!("failed to parse theme set {THEME_PATH}"))?;

        for mode in ["light", "dark"] {
            let count = theme_set
                .themes
                .iter()
                .filter(|theme| theme.mode.name() == mode)
                .count();
            if count == 0 {
                anyhow::bail!("theme set {THEME_PATH} is missing {mode} mode");
            }
            if count > 1 {
                anyhow::bail!("theme set {THEME_PATH} contains multiple {mode} themes");
            }
        }

        Ok(theme_set)
    }
}

// Khối `impl` liên kết hành vi của `AppAssets` với các trait hoặc method được khai báo bên trong.
impl AssetSource for AppAssets {
    // Hàm `load` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `load` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }

        if let Some(file) = AppFiles::get(path) {
            return Ok(Some(file.data));
        }
        ComponentAssets.load(path)
    }

    // Hàm `list` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `list` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = ComponentAssets.list(path)?;
        paths.extend(AppFiles::iter().filter_map(|p| p.starts_with(path).then(|| p.into())));
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{AppAssets, AppFiles, ComponentAssets};
    use crate::{AppLogo, IconName, IconVariant};
    use gpui_kit::component::{ThemeMode, ThemeSet};
    use gpui_kit::{AssetSource, component::IconNamed};
    use std::borrow::Cow;

    // Hàm `typed_catalog_matches_and_loads_every_embedded_icon` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `typed_catalog_matches_and_loads_every_embedded_icon` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn typed_catalog_matches_and_loads_every_heroicon() {
        let mut typed = BTreeSet::new();
        for name in IconName::ALL {
            for variant in [
                IconVariant::Outline,
                IconVariant::Solid,
                IconVariant::Mini,
                IconVariant::Micro,
            ] {
                let path = name.variant(variant).path();
                assert!(typed.insert(path.to_string()), "duplicate path {path}");
                assert!(AppAssets.load(&path).unwrap().is_some(), "missing {path}");
            }
        }
        let files: BTreeSet<_> = AppFiles::iter()
            .filter(|path| {
                [
                    "icons/outline/",
                    "icons/solid/",
                    "icons/mini/",
                    "icons/micro/",
                ]
                .iter()
                .any(|prefix| path.starts_with(prefix))
            })
            .map(|path| path.to_string())
            .collect();
        assert_eq!(typed, files);
    }

    // Hàm `source_preserves_component_assets_and_application_files` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `source_preserves_component_assets_and_application_files` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn source_preserves_component_assets_and_application_files() {
        let builtin = ComponentAssets.list("").unwrap();
        let all_paths: BTreeSet<_> = AppAssets.list("").unwrap().into_iter().collect();
        assert!(!builtin.is_empty());
        for path in builtin {
            assert_eq!(
                AppAssets.load(&path).unwrap(),
                ComponentAssets.load(&path).unwrap(),
                "{path}"
            );
            assert!(all_paths.contains(&path));
        }
        for path in AppFiles::iter() {
            assert_eq!(
                AppAssets.load(&path).unwrap().unwrap(),
                AppFiles::get(&path).unwrap().data
            );
            assert!(all_paths.iter().any(|listed| listed.as_ref() == path));
        }
        assert_eq!(
            AppAssets.load("missing-file.svg").is_err(),
            ComponentAssets.load("missing-file.svg").is_err()
        );
    }

    #[test]
    fn brand_logo_uses_the_logo_asset_path() {
        let path = AppLogo::brand().path();
        assert_eq!(path.as_ref(), "icons/logo/brand.svg");
        assert!(AppAssets.load(&path).unwrap().is_some(), "missing {path}");
    }

    fn theme_paths() -> Vec<Cow<'static, str>> {
        AppFiles::iter()
            .filter(|path| path.starts_with("themes/") && path.ends_with(".json"))
            .collect()
    }

    #[test]
    fn theme_files_are_embedded() {
        assert!(
            !theme_paths().is_empty(),
            "không có file theme nào được nhúng"
        );
    }

    #[test]
    fn every_theme_file_parses_as_a_theme_set() {
        let file = AppFiles::get("themes/app.json").expect("file phải tồn tại");
        let theme_set = serde_json::from_slice::<ThemeSet>(&file.data).expect("JSON hợp lệ");
        assert_eq!(theme_set.themes.len(), 2);
    }

    #[test]
    fn load_themes_returns_both_required_modes() {
        let theme_set = AppAssets::load_themes().unwrap();
        assert!(
            theme_set
                .themes
                .iter()
                .any(|theme| theme.mode == ThemeMode::Light)
        );
        assert!(
            theme_set
                .themes
                .iter()
                .any(|theme| theme.mode == ThemeMode::Dark)
        );
        assert_eq!(theme_paths(), vec![Cow::Borrowed("themes/app.json")]);
    }
}
