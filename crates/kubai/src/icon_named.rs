use gpui_icons_core::CatalogAssets;

use crate::{CATALOG, KubaiIcon, KubaiLine};

gpui_icons_core::impl_icon_named!(KubaiIcon => "kubai");
gpui_icons_core::impl_icon_named!(KubaiLine => "kubai");

pub const ASSETS: CatalogAssets = CatalogAssets::new("kubai", CATALOG);
