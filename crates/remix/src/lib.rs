//! The complete official Remix Icon set for [GPUI], built on `gpui-kit`.
//!
//! Every icon in Remix Icon 4.9.1 is available as an [`IconName`] variant, with
//! its official SVG source embedded in the binary. Icons render through GPUI's
//! SVG pipeline, so they use the current text color and size unless overridden.
//!
//! ```rust,ignore
//! use gpui_kit::*;
//! use gpui_icons_remix::{Icon, IconName};
//!
//! div()
//!     .child(Icon::new(IconName::PlayCircleFill).size(px(24.)))
//!     .child(IconName::Heart3Line);
//! ```
//!
//! [GPUI]: https://github.com/zed-industries/gpui

mod icon_set;

pub use icon_set::{Category, IconName};

use gpui_kit as gpui;

use gpui::{
    AnyElement, App, IntoElement, RenderOnce, StyleRefinement, Styled, Window,
    prelude::FluentBuilder as _, svg,
};

/// The Remix Icon release bundled by this crate.
pub const REMIX_ICON_VERSION: &str = "4.9.1";

/// An icon element.
///
/// An `Icon` inherits the current font size and text color. Use [`Styled`]
/// methods to change either, for example `.size(px(24.))` or `.text_color(red)`.
#[derive(Clone, IntoElement)]
pub struct Icon {
    name: IconName,
    style: StyleRefinement,
}

impl Icon {
    /// Create an icon for `name`.
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            style: StyleRefinement::default(),
        }
    }

    /// The icon being drawn.
    pub fn name(&self) -> IconName {
        self.name
    }

    /// Replace the icon, keeping the configured style.
    pub fn with_name(mut self, name: IconName) -> Self {
        self.name = name;
        self
    }
}

impl Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let text_size = window.text_style().font_size.to_pixels(window.rem_size());
        let has_size = self.style.size.width.is_some() || self.style.size.height.is_some();
        let mut style = self.style;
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
            .data(self.name.svg())
    }
}

impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Self::new(name)
    }
}

impl IconName {
    /// Create an icon element for this icon.
    pub fn icon(self) -> Icon {
        Icon::new(self)
    }
}

impl IntoElement for IconName {
    type Element = AnyElement;

    fn into_element(self) -> Self::Element {
        Icon::new(self).into_any_element()
    }
}

impl RenderOnce for IconName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Icon::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OFFICIAL_NAMES: &str = include_str!("../assets/remixicon-names.txt");

    #[test]
    fn every_official_icon_is_bundled() {
        let mut official: Vec<&str> = OFFICIAL_NAMES.lines().collect();
        let mut bundled: Vec<&str> = IconName::ALL.iter().map(|icon| icon.name()).collect();

        official.sort_unstable();
        bundled.sort_unstable();

        assert_eq!(bundled, official);
        assert_eq!(IconName::COUNT, official.len());
    }

    #[test]
    fn official_names_round_trip() {
        for icon in IconName::ALL.iter().copied() {
            assert_eq!(IconName::from_name(icon.name()), Some(icon));
        }
    }

    #[test]
    fn every_icon_embeds_a_complete_svg() {
        for icon in IconName::ALL.iter().copied() {
            let source = icon.svg();
            assert!(
                source.starts_with(b"<svg"),
                "{} does not start with <svg",
                icon.name()
            );
            assert!(
                source.ends_with(b"</svg>"),
                "{} does not end with </svg>",
                icon.name()
            );
            assert!(
                source
                    .windows(b"viewBox=\"0 0 24 24\"".len())
                    .any(|window| { window == b"viewBox=\"0 0 24 24\"" }),
                "{} is missing the 24x24 view box",
                icon.name()
            );
        }
    }

    #[test]
    fn categories_cover_every_icon() {
        let categorized: usize = Category::ALL
            .iter()
            .map(|category| category.icons().count())
            .sum();

        assert_eq!(categorized, IconName::COUNT);
    }
}
