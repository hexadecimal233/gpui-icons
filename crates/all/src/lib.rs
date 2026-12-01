//! One entry point for every enabled GPUI icon set.
//!
//! The shared element and data model live in [`gpui_icons_core`]. Each set is
//! feature-gated so applications pay only for the catalogs they enable.
//!
//! ```toml
//! gpui-icons = { version = "0.1", features = ["phosphor"] }
//! ```
//!
//! ```rust,ignore
//! use gpui_icons::{remix::RemixIcon, Icon};
//!
//! div().child(Icon::new(RemixIcon::ArrowLeftLine));
//! ```

pub use gpui_icons_core::*;

#[cfg(feature = "kubai")]
pub use gpui_icons_kubai as kubai;
#[cfg(feature = "kubai-duotone")]
pub use gpui_icons_kubai_duotone as kubai_duotone;
#[cfg(feature = "kubai-layered")]
pub use gpui_icons_kubai_layered as kubai_layered;
#[cfg(feature = "lucide")]
pub use gpui_icons_lucide as lucide;
#[cfg(feature = "phosphor")]
pub use gpui_icons_phosphor as phosphor;
#[cfg(feature = "remix")]
pub use gpui_icons_remix as remix;

/// All enabled sets, in preview order.
pub fn catalog_sets() -> Vec<SetCatalog> {
    let mut sets = Vec::new();

    #[cfg(feature = "remix")]
    sets.push(SetCatalog {
        descriptor: &remix::DESCRIPTOR,
        icons: remix::CATALOG,
    });
    #[cfg(feature = "phosphor")]
    sets.push(SetCatalog {
        descriptor: &phosphor::DESCRIPTOR,
        icons: phosphor::CATALOG,
    });
    #[cfg(feature = "lucide")]
    sets.push(SetCatalog {
        descriptor: &lucide::DESCRIPTOR,
        icons: lucide::CATALOG,
    });
    #[cfg(feature = "kubai")]
    sets.push(SetCatalog {
        descriptor: &kubai::DESCRIPTOR,
        icons: kubai::CATALOG,
    });
    #[cfg(feature = "kubai-duotone")]
    sets.push(SetCatalog {
        descriptor: &kubai_duotone::DESCRIPTOR,
        icons: kubai_duotone::CATALOG,
    });
    #[cfg(feature = "kubai-layered")]
    sets.push(SetCatalog {
        descriptor: &kubai_layered::DESCRIPTOR,
        icons: kubai_layered::CATALOG,
    });

    sets
}
