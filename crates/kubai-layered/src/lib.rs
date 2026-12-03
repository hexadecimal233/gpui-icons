//! Complete Kubai Icons layered set as GPUI data.
//!
//! `KubaiLayeredIcon` renders the `color` variant. [`KubaiLayered`] selects
//! `color` or `soft`.
//!
//! ```rust,ignore
//! use gpui_icons_core::Icon;
//! use gpui_icons_kubai_layered::{KubaiLayered, KubaiLayeredIcon, KubaiLayeredVariant};
//!
//! div()
//!     .child(Icon::new(KubaiLayeredIcon::Abacus))
//!     .child(Icon::new(KubaiLayered::new(KubaiLayeredIcon::Abacus, KubaiLayeredVariant::Soft)));
//! ```

mod generated;

pub use generated::*;
#[cfg(feature = "icon-named")]
mod icon_named;
use gpui_icons_core::{IconSetDescriptor, SetCatalog};
#[cfg(feature = "icon-named")]
pub use icon_named::ASSETS;

pub const DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
    id: "kubai-layered",
    name: "Kubai Icons (Layered)",
    version: "0.20.0",
    license: "MIT",
    source: "https://icons.kubai.design",
    default_style: Some("color"),
    icon_count: CATALOG.len(),
};

pub static PROVIDER: SetCatalog = SetCatalog::new(&DESCRIPTOR, CATALOG);

gpui_icons_core::impl_icon_element!(KubaiLayeredIcon);
gpui_icons_core::impl_icon_element!(KubaiLayered);

gpui_icons_core::icon_set_tests!();
