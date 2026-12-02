//! Shared base for the `gpui-icons` set crates.
//!
//! An icon set contributes data: an enum and a [`IconRecord`] catalog generated
//! from its official SVG files. Rendering, styling, searching and element
//! conversion live here once, so set crates do not implement their own icon
//! elements.

#[doc(hidden)]
pub use gpui_kit as gpui;

use gpui::{
    App, Image, ImageFormat, ImageSource, IntoElement, RenderOnce, StyleRefinement, Styled, Window,
    img, prelude::FluentBuilder, svg,
};

mod protocol;
pub use protocol::{
    AnyIcon, IconAsset, IconError, IconId, IconKey, IconProvider, icon_providers, register, resolve,
};

/// Static identity of one icon set.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IconSetDescriptor {
    /// Stable identifier used by catalogs and search results.
    pub id: &'static str,
    /// Human-readable name.
    pub name: &'static str,
    /// Bundled upstream release.
    pub version: &'static str,
    /// License of the bundled icons.
    pub license: &'static str,
    /// Upstream project URL.
    pub source: &'static str,
    /// Default style when a runtime id omits one.
    pub default_style: Option<&'static str>,
    /// Number of entries in the set's catalog, including style variants.
    pub icon_count: usize,
}

/// One bundled icon variant.
#[derive(Clone, Copy, Debug)]
pub struct IconRecord {
    /// Set id, matching [`IconSetDescriptor::id`].
    pub set: &'static str,
    /// Official icon name.
    pub name: &'static str,
    /// Official category, when the upstream set has one.
    pub category: Option<&'static str>,
    /// Style axis value, when the set has one (for example a Phosphor weight).
    pub style: Option<&'static str>,
    /// Official SVG bytes.
    pub svg: &'static [u8],
    /// Whether the SVG carries its own colors and must use [`ColorIcon`].
    pub colorful: bool,
}

impl IconRecord {
    /// Whether every whitespace-separated term appears in the name, category,
    /// style or set id. Matching is ASCII case-insensitive.
    pub fn matches(&self, query: &str) -> bool {
        let terms: Vec<String> = query
            .split_whitespace()
            .map(str::to_ascii_lowercase)
            .collect();
        if terms.is_empty() {
            return true;
        }

        terms.iter().all(|term| {
            self.name.contains(term.as_str())
                || self
                    .category
                    .is_some_and(|value| value.to_ascii_lowercase().contains(term.as_str()))
                || self
                    .style
                    .is_some_and(|value| value.to_ascii_lowercase().contains(term.as_str()))
                || self.set.contains(term.as_str())
        })
    }
}

/// A set catalog paired with its descriptor.
#[derive(Clone, Copy, Debug)]
pub struct SetCatalog {
    pub descriptor: &'static IconSetDescriptor,
    pub icons: &'static [IconRecord],
}

impl SetCatalog {
    pub const fn new(descriptor: &'static IconSetDescriptor, icons: &'static [IconRecord]) -> Self {
        Self { descriptor, icons }
    }
}

/// The data every icon in a set exposes.
pub trait IconData {
    fn official_name(&self) -> &'static str;
    fn category(&self) -> Option<&'static str>;
    fn style(&self) -> Option<&'static str>;
    fn svg(&self) -> &'static [u8];

    /// Whether this icon needs [`ColorIcon`] instead of the monochrome [`Icon`].
    fn is_colorful(&self) -> bool {
        false
    }
}

impl IconData for IconRecord {
    fn official_name(&self) -> &'static str {
        self.name
    }

    fn category(&self) -> Option<&'static str> {
        self.category
    }

    fn style(&self) -> Option<&'static str> {
        self.style
    }

    fn svg(&self) -> &'static [u8] {
        self.svg
    }

    fn is_colorful(&self) -> bool {
        self.colorful
    }
}

impl IconData for &'static IconRecord {
    fn official_name(&self) -> &'static str {
        self.name
    }

    fn category(&self) -> Option<&'static str> {
        self.category
    }

    fn style(&self) -> Option<&'static str> {
        self.style
    }

    fn svg(&self) -> &'static [u8] {
        self.svg
    }

    fn is_colorful(&self) -> bool {
        self.colorful
    }
}

/// The single icon element used by every set.
///
/// Monochrome data renders through GPUI's vector SVG mask and inherits the
/// surrounding font size and text color. Colorful data renders as a full-color
/// image through [`ColorIcon`]. Any [`Styled`] method can override size.
pub struct Icon<D: IconData + 'static> {
    data: D,
    style: StyleRefinement,
}

impl<D: IconData + 'static> Icon<D> {
    pub fn new(data: D) -> Self {
        Self {
            data,
            style: StyleRefinement::default(),
        }
    }

    pub fn data(&self) -> &D {
        &self.data
    }

    pub fn with_data(mut self, data: D) -> Self {
        self.data = data;
        self
    }
}

impl<D: IconData + 'static> Styled for Icon<D> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<D: IconData + 'static> RenderOnce for Icon<D> {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let Icon { data, style } = self;
        if data.is_colorful() {
            let mut color = ColorIcon::new(data);
            *color.style() = style;
            return color.into_any_element();
        }

        let text_size = window.text_style().font_size.to_pixels(window.rem_size());
        let has_size = style.size.width.is_some() || style.size.height.is_some();
        let mut style = style;
        if style.text.color.is_none() {
            style.text.color = Some(window.text_style().color);
        }

        svg()
            .map(|mut element| {
                *element.style() = style;
                element
            })
            .flex_shrink_0()
            .when(!has_size, |element| element.size(text_size))
            .data(data.svg())
            .into_any_element()
    }
}

impl<D: IconData + 'static> IntoElement for Icon<D> {
    type Element = gpui::ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

/// A full-color SVG icon element.
///
/// GPUI's `svg` element is a single-color mask, so multi-color SVGs render
/// through an image source instead. GPUI caches the rasterized image by content;
/// the first frame that draws an icon may be blank until that load completes.
pub struct ColorIcon<D: IconData + 'static> {
    data: D,
    style: StyleRefinement,
}

impl<D: IconData + 'static> ColorIcon<D> {
    pub fn new(data: D) -> Self {
        Self {
            data,
            style: StyleRefinement::default(),
        }
    }

    pub fn data(&self) -> &D {
        &self.data
    }

    pub fn with_data(mut self, data: D) -> Self {
        self.data = data;
        self
    }
}

impl<D: IconData + 'static> Styled for ColorIcon<D> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<D: IconData + 'static> RenderOnce for ColorIcon<D> {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let text_size = window.text_style().font_size.to_pixels(window.rem_size());
        let has_size = self.style.size.width.is_some() || self.style.size.height.is_some();
        let style = self.style;
        let image = Image::from_bytes(ImageFormat::Svg, self.data.svg().to_vec());

        img(ImageSource::Image(std::sync::Arc::new(image)))
            .map(|mut element| {
                *element.style() = style;
                element
            })
            .flex_shrink_0()
            .when(!has_size, |element| element.size(text_size))
    }
}

impl<D: IconData + 'static> IntoElement for ColorIcon<D> {
    type Element = gpui::ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

#[doc(hidden)]
pub mod __private {
    use super::*;

    pub fn validate_catalog(set_id: &str, catalog: &[IconRecord]) {
        assert!(!catalog.is_empty(), "{set_id} catalog is empty");

        let mut seen = std::collections::HashSet::new();
        for record in catalog {
            assert_eq!(record.set, set_id, "{} has the wrong set id", record.name);
            assert!(!record.name.is_empty(), "{set_id} contains an empty name");
            assert!(
                seen.insert((record.name, record.style)),
                "{set_id} contains duplicate name/style: {} {:?}",
                record.name,
                record.style
            );
            assert!(
                svg_is_complete(record.svg),
                "{set_id}/{} is not a complete SVG document",
                record.name
            );
        }
    }

    pub fn svg_is_complete(source: &[u8]) -> bool {
        let Ok(text) = std::str::from_utf8(source) else {
            return false;
        };
        let start = text.trim_start();
        let body = start
            .strip_prefix("<!--")
            .and_then(|rest| rest.find("-->").map(|end| &rest[end + 3..]))
            .map(str::trim_start)
            .unwrap_or(start);
        body.starts_with("<svg") && text.trim_end().ends_with("</svg>")
    }

    pub fn assert_svgs_parse(catalog: &[IconRecord]) {
        let renderer = gpui::SvgRenderer::new(std::sync::Arc::new(()));
        for record in catalog {
            renderer
                .parse_svg(record.svg)
                .unwrap_or_else(|error| panic!("{}/{}: {error}", record.set, record.name));
        }
    }
}

/// Implement GPUI element conversion for one icon key type.
#[doc(hidden)]
#[macro_export]
macro_rules! impl_icon_element {
    ($type:ty) => {
        impl $crate::gpui::IntoElement for $type {
            type Element = $crate::gpui::AnyElement;

            fn into_element(self) -> Self::Element {
                $crate::gpui::IntoElement::into_any_element($crate::Icon::new(self))
            }
        }

        impl $crate::gpui::RenderOnce for $type {
            fn render(
                self,
                _: &mut $crate::gpui::Window,
                _: &mut $crate::gpui::App,
            ) -> impl $crate::gpui::IntoElement {
                $crate::Icon::new(self)
            }
        }
    };
}

#[cfg(feature = "icon-named")]
mod icon_named;
#[cfg(feature = "icon-named")]
pub use icon_named::{CatalogAssets, IconNamed, icon_path};

/// Implement `gpui-kit-assets`'s `IconNamed` for one icon key type.
#[cfg(feature = "icon-named")]
#[macro_export]
macro_rules! impl_icon_named {
    ($type:ty => $set:literal) => {
        impl $crate::IconNamed for $type {
            fn path(self) -> $crate::gpui::SharedString {
                $crate::icon_path(
                    $set,
                    $crate::IconData::official_name(&self),
                    $crate::IconData::style(&self),
                )
            }
        }
    };
}

/// Tests every data-only icon set shares.
#[doc(hidden)]
#[macro_export]
macro_rules! icon_set_tests {
    ($type:ty, $set:literal) => {
        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn catalog_is_valid() {
                $crate::__private::validate_catalog($set, CATALOG);
            }

            #[test]
            fn svgs_parse_with_gpui() {
                $crate::__private::assert_svgs_parse(CATALOG);
            }

            #[test]
            fn names_round_trip() {
                for icon in <$type>::ALL.iter().copied() {
                    assert_eq!(<$type>::from_name(icon.name()), Some(icon));
                }
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const SVG: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";

    fn record(name: &'static str, category: Option<&'static str>) -> IconRecord {
        IconRecord {
            set: "test",
            name,
            category,
            style: None,
            svg: SVG,
            colorful: false,
        }
    }

    #[test]
    fn search_matches_name_category_and_terms() {
        let arrow = record("arrow-left-line", Some("Arrows"));
        assert!(arrow.matches(""));
        assert!(arrow.matches("ARROW"));
        assert!(arrow.matches("left arrows"));
        assert!(!arrow.matches("heart"));
    }

    #[test]
    fn catalog_validation_rejects_duplicates() {
        let catalog = [record("one", None), record("one", None)];
        let result = std::panic::catch_unwind(|| __private::validate_catalog("test", &catalog));
        assert!(result.is_err());
    }
}
