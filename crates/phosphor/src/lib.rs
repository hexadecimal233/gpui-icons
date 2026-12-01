//! Complete Phosphor icon set as GPUI data.
//!
//! `PhosphorIcon` carries an icon name and renders at the regular weight.
//! [`Phosphor`] pairs a name with a [`Weight`] when another weight is needed.
//!
//! ```rust,ignore
//! use gpui_icons_core::Icon;
//! use gpui_icons_phosphor::{Phosphor, PhosphorIcon, Weight};
//!
//! div()
//!     .child(Icon::new(PhosphorIcon::Acorn))
//!     .child(Icon::new(Phosphor::new(PhosphorIcon::Acorn, Weight::Bold)));
//! ```

mod generated;

pub use generated::*;
use gpui_icons_core::IconSetDescriptor;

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
    fn every_icon_has_every_weight() {
        assert_eq!(CATALOG.len(), PhosphorIcon::COUNT * Weight::COUNT);

        for icon in PhosphorIcon::ALL.iter().copied() {
            for weight in Weight::ALL.iter().copied() {
                let phosphor = Phosphor::new(icon, weight);
                assert_eq!(phosphor.name(), icon.name());
                assert_eq!(phosphor.style(), Some(weight.label()));
                assert!(!phosphor.svg().is_empty());
            }
        }
    }

    #[test]
    fn names_and_weights_round_trip() {
        for icon in PhosphorIcon::ALL.iter().copied() {
            assert_eq!(PhosphorIcon::from_name(icon.name()), Some(icon));
        }
        for weight in Weight::ALL.iter().copied() {
            assert_eq!(Weight::from_name(weight.label()), Some(weight));
        }
    }

    #[test]
    fn default_weight_is_regular() {
        assert_eq!(Weight::default(), Weight::Regular);
        assert_eq!(
            PhosphorIcon::Acorn.svg(),
            Phosphor::new(PhosphorIcon::Acorn, Weight::Regular).svg()
        );
    }
}
