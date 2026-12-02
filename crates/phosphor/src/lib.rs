//! Complete Phosphor icon set as GPUI data.
//!
//! `PhosphorIcon` carries an icon name and renders at the regular variant.
//! [`Phosphor`] pairs a name with a [`Variant`] when another variant is needed.
//!
//! ```rust,ignore
//! use gpui_icons_core::Icon;
//! use gpui_icons_phosphor::{Phosphor, PhosphorIcon, Variant};
//!
//! div()
//!     .child(Icon::new(PhosphorIcon::Acorn))
//!     .child(Icon::new(Phosphor::new(PhosphorIcon::Acorn, Variant::Bold)));
//! ```

mod generated;

pub use generated::*;
#[cfg(feature = "icon-named")]
mod icon_named;
use gpui_icons_core::IconSetDescriptor;
#[cfg(feature = "icon-named")]
pub use icon_named::ASSETS;

pub const DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
    id: "phosphor",
    name: "Phosphor Icons",
    version: "2.1.1",
    license: "MIT",
    source: "https://phosphoricons.com",
    icon_count: CATALOG.len(),
};

gpui_icons_core::impl_icon_element!(PhosphorIcon);
gpui_icons_core::impl_icon_element!(Phosphor);

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_icons_core::IconData;

    #[test]
    fn catalog_is_valid() {
        gpui_icons_core::__private::validate_catalog("phosphor", CATALOG);
    }

    #[test]
    fn svgs_parse_with_gpui() {
        gpui_icons_core::__private::assert_svgs_parse(CATALOG);
    }

    #[test]
    fn every_icon_has_every_variant() {
        assert_eq!(CATALOG.len(), PhosphorIcon::COUNT * Variant::COUNT);

        for icon in PhosphorIcon::ALL.iter().copied() {
            for variant in Variant::ALL.iter().copied() {
                let phosphor = Phosphor::new(icon, variant);
                assert_eq!(phosphor.name(), icon.name());
                assert_eq!(phosphor.style(), Some(variant.label()));
                assert!(!phosphor.svg().is_empty());
            }
        }
    }

    #[test]
    fn names_and_variants_round_trip() {
        for icon in PhosphorIcon::ALL.iter().copied() {
            assert_eq!(PhosphorIcon::from_name(icon.name()), Some(icon));
        }
        for variant in Variant::ALL.iter().copied() {
            assert_eq!(Variant::from_name(variant.label()), Some(variant));
        }
    }

    #[test]
    fn default_variant_is_regular() {
        assert_eq!(Variant::default(), Variant::Regular);
        assert_eq!(
            PhosphorIcon::Acorn.svg(),
            Phosphor::new(PhosphorIcon::Acorn, Variant::Regular).svg()
        );
    }
}
