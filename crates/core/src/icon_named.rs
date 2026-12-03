use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString};

use crate::{IconAsset, IconId, IconKey, icon_providers, resolve};

pub use gpui_kit::assets::IconNamed;

impl IconId {
    /// Stable GPUI asset path for this icon.
    pub fn asset_path(&self) -> SharedString {
        match self.style() {
            Some(style) => format!("gpui-icons/{}/{style}/{}.svg", self.set(), self.name()).into(),
            None => format!("gpui-icons/{}/{}.svg", self.set(), self.name()).into(),
        }
    }

    /// Parse a path produced by [`IconId::asset_path`].
    pub fn from_asset_path(path: &str) -> Option<Self> {
        let rest = path.strip_prefix("gpui-icons/")?.strip_suffix(".svg")?;
        let parts: Vec<&str> = rest.split('/').collect();
        match parts.as_slice() {
            [set, name] if !set.is_empty() && !name.is_empty() => Some(Self::new(*set, *name)),
            [set, style, name] if !set.is_empty() && !style.is_empty() && !name.is_empty() => {
                Some(Self::new(*set, *name).with_style(*style))
            }
            _ => None,
        }
    }
}

impl IconNamed for IconId {
    fn path(self) -> SharedString {
        self.asset_path()
    }
}

/// Top-level `AssetSource` for every registered embedded SVG provider.
///
/// Providers returning [`IconAsset::Path`] or [`IconAsset::Render`] need their
/// own source; this source returns `None` for them so applications can fall
/// back to another `AssetSource`.
#[derive(Clone, Copy, Debug, Default)]
pub struct IconAssets;

impl AssetSource for IconAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let Some(id) = IconId::from_asset_path(path) else {
            return Ok(None);
        };
        Ok(match resolve(&id) {
            Ok(IconAsset::Svg { bytes, .. }) => Some(Cow::Borrowed(bytes)),
            _ => None,
        })
    }

    fn list(&self, prefix: &str) -> Result<Vec<SharedString>> {
        let mut paths: Vec<SharedString> = icon_providers()
            .into_iter()
            .flat_map(|provider| provider.catalog().iter())
            .map(|record| record.id().asset_path())
            .filter(|path| path.starts_with(prefix))
            .collect();
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IconRecord, IconSetDescriptor, SetCatalog, register};

    const SVG: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    const RECORDS: &[IconRecord] = &[IconRecord {
        set: "icon-assets-test",
        name: "arrow-left",
        category: None,
        style: Some("solid"),
        svg: SVG,
        colorful: false,
    }];
    static DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
        id: "icon-assets-test",
        name: "Icon Assets Test",
        version: "1",
        license: "MIT",
        source: "https://example.com",
        default_style: Some("solid"),
        icon_count: 1,
    };
    static PROVIDER: SetCatalog = SetCatalog::new(&DESCRIPTOR, RECORDS);

    #[test]
    fn ids_convert_between_paths_and_back() {
        let id = IconId::new("icon-assets-test", "arrow-left").with_style("solid");
        assert_eq!(
            id.asset_path(),
            "gpui-icons/icon-assets-test/solid/arrow-left.svg"
        );
        assert_eq!(IconId::from_asset_path(&id.asset_path()), Some(id));

        let plain = IconId::new("icon-assets-test", "arrow-left");
        assert_eq!(IconId::from_asset_path(&plain.asset_path()), Some(plain));
        assert_eq!(IconId::from_asset_path("nope"), None);
    }

    #[test]
    fn top_level_assets_serve_registered_svgs() {
        register(&PROVIDER).unwrap();
        let assets = IconAssets;
        let path = "gpui-icons/icon-assets-test/solid/arrow-left.svg";

        assert_eq!(assets.load(path).unwrap().unwrap().as_ref(), SVG);
        assert!(
            assets
                .load("gpui-icons/icon-assets-test/missing.svg")
                .unwrap()
                .is_none()
        );
        let paths = assets.list("gpui-icons/icon-assets-test").unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], path);
    }
}
