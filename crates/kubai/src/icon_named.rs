use gpui_icons_core::CatalogAssets;

use crate::{CATALOG, Kubai, KubaiIcon};

gpui_icons_core::impl_icon_named!(KubaiIcon => "kubai");
gpui_icons_core::impl_icon_named!(Kubai => "kubai");

pub const ASSETS: CatalogAssets = CatalogAssets::new("kubai", CATALOG);
