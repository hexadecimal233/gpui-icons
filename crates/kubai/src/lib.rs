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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_icons_core::IconData;

    #[test]
    fn catalog_is_valid() {
        gpui_icons_core::__private::validate_catalog("kubai", CATALOG);
    }

    #[test]
    fn svgs_parse_with_gpui() {
        gpui_icons_core::__private::assert_svgs_parse(CATALOG);
    }

    #[test]
    fn every_icon_has_every_variant() {
        assert_eq!(CATALOG.len(), KubaiIcon::COUNT * KubaiVariant::COUNT);

        for icon in KubaiIcon::ALL.iter().copied() {
            for variant in KubaiVariant::ALL.iter().copied() {
                let line = Kubai::new(icon, variant);
                assert_eq!(line.name(), icon.name());
                assert_eq!(line.style(), Some(variant.label()));
                assert!(!line.svg().is_empty());
            }
        }
    }

    #[test]
    fn names_and_variants_round_trip() {
        for icon in KubaiIcon::ALL.iter().copied() {
            assert_eq!(KubaiIcon::from_name(icon.name()), Some(icon));
        }
        for variant in KubaiVariant::ALL.iter().copied() {
            assert_eq!(KubaiVariant::from_name(variant.label()), Some(variant));
        }
    }

    #[test]
    fn default_variant_is_outline() {
        assert_eq!(KubaiVariant::default(), KubaiVariant::Outline);
        assert_eq!(
            KubaiIcon::ArrowLeft.svg(),
            Kubai::new(KubaiIcon::ArrowLeft, KubaiVariant::Outline).svg()
        );
    }

    #[test]
    fn categories_are_preserved() {
        assert_eq!(KubaiIcon::ArrowLeft.category(), Some("arrows"));
    }
}
