//! Ikon yang ditanam ke binary: bawaan gpui-component ditambah [`ExtraIcons`].

use std::borrow::Cow;

use gpui_kit::{
    AssetSource, Result, SharedString,
    assets::{Assets, icon_assets},
};

icon_assets!(
    ExtraIcons,
    [
        CircleAlert,
        FilePlus,
        FolderPlus,
        RotateCcw,
        TextSearch,
        TriangleAlert
    ]
);

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match ExtraIcons.load(path)? {
            Some(icon) => Ok(Some(icon)),
            None => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = Assets.list(path)?;
        paths.extend(ExtraIcons.list(path)?);
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{AssetSource as _, assets::IconName};

    use super::AppAssets;

    /// Ikon di luar daftar bawaan tampil kosong kalau tidak ditanam.
    #[test]
    fn icons_used_by_the_app_are_embedded() {
        for icon in [
            IconName::FilePlus,
            IconName::FolderPlus,
            IconName::Folder,
            IconName::Search,
            IconName::TextSearch,
            IconName::ArrowUp,
            IconName::ArrowDown,
            IconName::CircleAlert,
            IconName::RotateCcw,
            IconName::TriangleAlert,
        ] {
            let path = icon.path();
            assert!(AppAssets.load(&path).unwrap().is_some(), "{path}");
        }
    }
}
