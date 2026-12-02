use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

use crate::IconRecord;

pub use gpui_kit::assets::IconNamed;

/// Stable asset path for one icon record.
pub fn icon_path(set: &str, name: &str, style: Option<&str>) -> SharedString {
    match style {
        Some(style) => format!("gpui-icons/{set}/{style}/{name}.svg").into(),
        None => format!("gpui-icons/{set}/{name}.svg").into(),
    }
}

fn record_path(set: &str, record: &IconRecord) -> String {
    match record.style {
        Some(style) => format!("gpui-icons/{set}/{style}/{}.svg", record.name),
        None => format!("gpui-icons/{set}/{}.svg", record.name),
    }
}

/// An `AssetSource` backed by one set's embedded catalog.
#[derive(Clone, Copy, Debug)]
pub struct CatalogAssets {
    pub set: &'static str,
    pub catalog: &'static [IconRecord],
}

impl CatalogAssets {
    pub const fn new(set: &'static str, catalog: &'static [IconRecord]) -> Self {
        Self { set, catalog }
    }
}

impl AssetSource for CatalogAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(self
            .catalog
            .iter()
            .find(|record| record_path(self.set, record) == path)
            .map(|record| Cow::Borrowed(record.svg)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(self
            .catalog
            .iter()
            .map(|record| record_path(self.set, record))
            .filter(|candidate| candidate.starts_with(path))
            .map(Into::into)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SVG: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    const RECORDS: &[IconRecord] = &[IconRecord {
        set: "test",
        name: "arrow-left",
        category: None,
        style: Some("solid"),
        svg: SVG,
        colorful: false,
    }];

    #[test]
    fn paths_include_style_when_present() {
        assert_eq!(
            icon_path("test", "arrow-left", Some("solid")).to_string(),
            "gpui-icons/test/solid/arrow-left.svg"
        );
        assert_eq!(
            icon_path("test", "arrow-left", None).to_string(),
            "gpui-icons/test/arrow-left.svg"
        );
    }

    #[test]
    fn catalog_assets_load_and_list_paths() {
        let assets = CatalogAssets::new("test", RECORDS);
        let path = "gpui-icons/test/solid/arrow-left.svg";

        assert_eq!(assets.load(path).unwrap().unwrap().as_ref(), SVG);
        assert!(
            assets
                .load("gpui-icons/test/arrow-left.svg")
                .unwrap()
                .is_none()
        );
        let paths = assets.list("gpui-icons/test").unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], path);
    }
}
