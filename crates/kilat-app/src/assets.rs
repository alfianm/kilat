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

/// Petir Kilat, sebentuk dengan yang di ikon aplikasi (`script/make-icon.py`).
pub const BOLT: &str = "icons/kilat.svg";
const BOLT_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path d="M58 10 26 56h21l-7 34 34-48H53l9-32Z"/></svg>"#;

pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == BOLT {
            return Ok(Some(Cow::Borrowed(BOLT_SVG)));
        }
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

    use super::{AppAssets, BOLT};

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
        assert!(AppAssets.load(BOLT).unwrap().is_some());
    }
}
