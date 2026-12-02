//! Complete official Remix Icon set as GPUI data.
//!
//! Rendering, styling and element conversion come from [`gpui_icons_core`].
//!
//! ```rust,ignore
//! use gpui_icons_core::Icon;
//! use gpui_icons_remix::RemixIcon;
//!
//! div().child(Icon::new(RemixIcon::ArrowLeftLine).size(px(24.)));
//! ```

mod generated;

pub use generated::*;
#[cfg(feature = "icon-named")]
mod icon_named;
use gpui_icons_core::{IconSetDescriptor, SetCatalog};
#[cfg(feature = "icon-named")]
pub use icon_named::ASSETS;

pub const DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
    id: "remix",
    name: "Remix Icon",
    version: "4.9.1",
    license: "Remix Icon License 1.0",
    source: "https://remixicon.com",
    default_style: None,
    icon_count: CATALOG.len(),
};

pub static PROVIDER: SetCatalog = SetCatalog::new(&DESCRIPTOR, CATALOG);

gpui_icons_core::impl_icon_element!(RemixIcon);
gpui_icons_core::icon_set_tests!(RemixIcon, "remix");
