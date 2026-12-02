use gpui_icons_core::CatalogAssets;

use crate::{CATALOG, KubaiLayered, KubaiLayeredIcon};

gpui_icons_core::impl_icon_named!(KubaiLayeredIcon => "kubai-layered");
gpui_icons_core::impl_icon_named!(KubaiLayered => "kubai-layered");

pub const ASSETS: CatalogAssets = CatalogAssets::new("kubai-layered", CATALOG);
