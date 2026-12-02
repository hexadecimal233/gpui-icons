//! Complete official Lucide icon set as GPUI data.
//!
//! Rendering, styling and element conversion come from [`gpui_icons_core`].

mod generated;

pub use generated::*;
#[cfg(feature = "icon-named")]
mod icon_named;
use gpui_icons_core::{IconSetDescriptor, SetCatalog};
#[cfg(feature = "icon-named")]
pub use icon_named::ASSETS;

pub const DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
    id: "lucide",
    name: "Lucide",
    version: "1.85.0",
    license: "ISC",
    source: "https://lucide.dev",
    default_style: None,
    icon_count: CATALOG.len(),
};

pub static PROVIDER: SetCatalog = SetCatalog::new(&DESCRIPTOR, CATALOG);

gpui_icons_core::impl_icon_element!(LucideIcon);
gpui_icons_core::icon_set_tests!(LucideIcon, "lucide");
