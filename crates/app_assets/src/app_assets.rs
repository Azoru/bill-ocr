use gpui_kit::assets::Assets as ComponentAssets;
use gpui_kit::*;
use rust_embed::RustEmbed;
use std::borrow::Cow;

#[derive(RustEmbed)]
#[folder = "$WORKSPACE_ASSETS_DIR"]
#[include = "icons/**/*.svg"]
#[include = "images/**/*.png"]
#[include = "images/**/*.jpg"]
#[include = "images/**/*.jpeg"]
struct AppFiles;

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }

        if let Some(file) = AppFiles::get(path) {
            return Ok(Some(file.data));
        }
        ComponentAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = ComponentAssets.list(path)?;
        paths.extend(AppFiles::iter().filter_map(|p| p.starts_with(path).then(|| p.into())));
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use gpui_kit::{AssetSource, component::IconNamed};

    use super::{AppAssets, AppFiles, ComponentAssets};
    use crate::{IconName, IconVariant};

    #[test]
    fn typed_catalog_matches_and_loads_every_embedded_icon() {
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
            .filter(|path| path.starts_with("icons/") && path.ends_with(".svg"))
            .map(|path| path.to_string())
            .collect();
        assert_eq!(typed, files);
    }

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
}
