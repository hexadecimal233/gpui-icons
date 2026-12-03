//! Complete Phosphor icon set as GPUI data.
//!
//! `PhosphorIcon` carries an icon name and renders at the regular variant.
//! [`Phosphor`] pairs a name with a [`PhosphorVariant`] when another variant is needed.
//!
//! ```rust,ignore
//! use gpui_icons_core::Icon;
//! use gpui_icons_phosphor::{Phosphor, PhosphorIcon, PhosphorVariant};
//!
//! div()
//!     .child(Icon::new(PhosphorIcon::Acorn))
//!     .child(Icon::new(Phosphor::new(PhosphorIcon::Acorn, PhosphorVariant::Bold)));
//! ```

mod generated;

pub use generated::*;
#[cfg(feature = "icon-named")]
mod icon_named;
use gpui_icons_core::{IconSetDescriptor, SetCatalog};
#[cfg(feature = "icon-named")]
pub use icon_named::ASSETS;

pub const DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
    id: "phosphor",
    name: "Phosphor Icons",
    version: "2.1.1",
    license: "MIT",
    source: "https://phosphoricons.com",
    default_style: Some("regular"),
    icon_count: CATALOG.len(),
};

pub static PROVIDER: SetCatalog = SetCatalog::new(&DESCRIPTOR, CATALOG);

gpui_icons_core::impl_icon_element!(PhosphorIcon);
gpui_icons_core::impl_icon_element!(Phosphor);

gpui_icons_core::icon_set_tests!();
