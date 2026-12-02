use gpui_icons_core::CatalogAssets;

use crate::{CATALOG, Phosphor, PhosphorIcon};

gpui_icons_core::impl_icon_named!(PhosphorIcon => "phosphor");
gpui_icons_core::impl_icon_named!(Phosphor => "phosphor");

pub const ASSETS: CatalogAssets = CatalogAssets::new("phosphor", CATALOG);
