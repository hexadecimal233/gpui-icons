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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_icons_core::IconData;

    #[test]
    fn catalog_is_valid() {
        gpui_icons_core::__private::validate_catalog("kubai-layered", CATALOG);
    }

    #[test]
    fn svgs_parse_with_gpui() {
        gpui_icons_core::__private::assert_svgs_parse(CATALOG);
    }

    #[test]
    fn every_icon_has_every_variant() {
        assert_eq!(
            CATALOG.len(),
            KubaiLayeredIcon::COUNT * KubaiLayeredVariant::COUNT
        );

        for icon in KubaiLayeredIcon::ALL.iter().copied() {
            for variant in KubaiLayeredVariant::ALL.iter().copied() {
                let layered = KubaiLayered::new(icon, variant);
                assert_eq!(layered.name(), icon.name());
                assert_eq!(layered.style(), Some(variant.label()));
                assert!(!layered.svg().is_empty());
            }
        }
    }

    #[test]
    fn names_and_variants_round_trip() {
        for icon in KubaiLayeredIcon::ALL.iter().copied() {
            assert_eq!(KubaiLayeredIcon::from_name(icon.name()), Some(icon));
        }
        for variant in KubaiLayeredVariant::ALL.iter().copied() {
            assert_eq!(
                KubaiLayeredVariant::from_name(variant.label()),
                Some(variant)
            );
        }
    }

    #[test]
    fn default_variant_is_color() {
        assert_eq!(KubaiLayeredVariant::default(), KubaiLayeredVariant::Color);
        assert_eq!(
            KubaiLayeredIcon::Abacus.svg(),
            KubaiLayered::new(KubaiLayeredIcon::Abacus, KubaiLayeredVariant::Color).svg()
        );
    }

    #[test]
    fn categories_are_preserved() {
        assert_eq!(KubaiLayeredIcon::Abacus.category(), Some("education"));
    }
}
