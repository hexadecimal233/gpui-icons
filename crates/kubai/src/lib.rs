//! Complete Kubai Icons line set as GPUI data.
//!
//! Rendering, styling and element conversion come from [`gpui_icons_core`].

mod generated;

pub use generated::*;
use gpui_icons_core::IconSetDescriptor;

pub const DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
    id: "kubai",
    name: "Kubai Icons (Line)",
    version: "master@4c14a6f1",
    license: "MIT",
    source: "https://icons.kubai.design",
    icon_count: CATALOG.len(),
};

gpui_icons_core::impl_icon_element!(KubaiIcon);
gpui_icons_core::icon_set_tests!(KubaiIcon, "kubai");
