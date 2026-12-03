//! Complete Kubai Icons line set as GPUI data.
//!
//! `KubaiIcon` renders the `outline` variant. [`Kubai`] selects one of the
//! four line variants: `outline`, `line-duo`, `fill`, `solid-tint`.
//!
//! ```rust,ignore
//! use gpui_icons_core::Icon;
//! use gpui_icons_kubai::{KubaiIcon, Kubai, KubaiVariant};
//!
//! div()
//!     .child(Icon::new(KubaiIcon::ArrowLeft))
//!     .child(Icon::new(Kubai::new(KubaiIcon::ArrowLeft, KubaiVariant::Fill)));
//! ```

mod generated;

pub use generated::*;
#[cfg(feature = "icon-named")]
mod icon_named;
use gpui_icons_core::{IconSetDescriptor, SetCatalog};
#[cfg(feature = "icon-named")]
pub use icon_named::ASSETS;

pub const DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
    id: "kubai",
    name: "Kubai Icons (Line)",
    version: "0.20.0",
    license: "MIT",
    source: "https://icons.kubai.design",
    default_style: Some("outline"),
    icon_count: CATALOG.len(),
};

pub static PROVIDER: SetCatalog = SetCatalog::new(&DESCRIPTOR, CATALOG);

gpui_icons_core::impl_icon_element!(KubaiIcon);
gpui_icons_core::impl_icon_element!(Kubai);

gpui_icons_core::icon_set_tests!();
