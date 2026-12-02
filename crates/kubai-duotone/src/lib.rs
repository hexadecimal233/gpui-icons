//! Complete Kubai Icons duotone set as GPUI data.
//!
//! ```rust,ignore
//! use gpui_icons_core::Icon;
//! use gpui_icons_kubai_duotone::KubaiDuotoneIcon;
//!
//! div().child(Icon::new(KubaiDuotoneIcon::Lock));
//! ```

mod generated;

pub use generated::*;
#[cfg(feature = "icon-named")]
mod icon_named;
use gpui_icons_core::{IconSetDescriptor, SetCatalog};
#[cfg(feature = "icon-named")]
pub use icon_named::ASSETS;

pub const DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
    id: "kubai-duotone",
    name: "Kubai Icons (Duotone)",
    version: "0.20.0",
    license: "MIT",
    source: "https://icons.kubai.design",
    default_style: None,
    icon_count: CATALOG.len(),
};

pub static PROVIDER: SetCatalog = SetCatalog::new(&DESCRIPTOR, CATALOG);

gpui_icons_core::impl_icon_element!(KubaiDuotoneIcon);
gpui_icons_core::icon_set_tests!(KubaiDuotoneIcon, "kubai-duotone");
