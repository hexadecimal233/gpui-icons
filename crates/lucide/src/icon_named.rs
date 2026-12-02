use gpui_icons_core::CatalogAssets;

use crate::{CATALOG, LucideIcon};

gpui_icons_core::impl_icon_named!(LucideIcon => "lucide");

pub const ASSETS: CatalogAssets = CatalogAssets::new("lucide", CATALOG);
