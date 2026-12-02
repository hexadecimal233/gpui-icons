use std::{
    fmt,
    sync::{Arc, LazyLock, RwLock},
};

use super::gpui::{
    AnyElement, App, Image, ImageFormat, ImageSource, IntoElement, RenderImage, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, div, img, prelude::FluentBuilder, svg,
};
use super::{IconRecord, IconSetDescriptor, SetCatalog};

/// Runtime identity for an icon, independent of its Rust enum.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct IconId {
    set: SharedString,
    name: SharedString,
    style: Option<SharedString>,
}

impl IconId {
    pub fn new(set: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            set: set.into(),
            name: name.into(),
            style: None,
        }
    }

    pub fn with_style(mut self, style: impl Into<SharedString>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Parse `set:name`, `set/name`, or `set:name@style`.
    pub fn parse(value: &str) -> Result<Self, IconError> {
        let (set, rest) = value
            .split_once(':')
            .or_else(|| value.split_once('/'))
            .ok_or_else(|| IconError::InvalidId(value.to_owned()))?;
        let (name, style) = match rest.split_once('@') {
            Some((name, style)) => (name, Some(style)),
            None => (rest, None),
        };
        if set.is_empty() || name.is_empty() || style.is_some_and(str::is_empty) {
            return Err(IconError::InvalidId(value.to_owned()));
        }
        let id = Self::new(set, name);
        Ok(match style {
            Some(style) => id.with_style(style),
            None => id,
        })
    }

    pub fn set(&self) -> &str {
        &self.set
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn style(&self) -> Option<&str> {
        self.style.as_deref()
    }
}

impl fmt::Display for IconId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.set, self.name)?;
        if let Some(style) = &self.style {
            write!(formatter, "@{style}")?;
        }
        Ok(())
    }
}

/// A typed icon key that can produce its runtime identity.
pub trait IconKey {
    fn id(self) -> IconId;
}

impl IconKey for &'static IconRecord {
    fn id(self) -> IconId {
        let id = IconId::new(self.set, self.name);
        match self.style {
            Some(style) => id.with_style(style),
            None => id,
        }
    }
}

/// The resolved form of an icon that a provider can hand to GPUI.
pub enum IconAsset {
    /// Embedded SVG bytes with an optional full-color flag.
    Svg {
        bytes: &'static [u8],
        colorful: bool,
    },
    /// An SVG path served by an application `AssetSource`.
    Path(SharedString),
    /// A pre-rendered image, for non-SVG backends.
    Render(Arc<RenderImage>),
}

/// Errors returned while resolving a runtime icon.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IconError {
    InvalidId(String),
    UnknownSet(String),
    UnknownIcon {
        set: String,
        name: String,
        style: Option<String>,
    },
    DuplicateSet(String),
}

impl fmt::Display for IconError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId(value) => write!(formatter, "invalid icon id: {value}"),
            Self::UnknownSet(set) => write!(formatter, "unknown icon set: {set}"),
            Self::UnknownIcon { set, name, style } => match style {
                Some(style) => write!(formatter, "unknown icon: {set}:{name}@{style}"),
                None => write!(formatter, "unknown icon: {set}:{name}"),
            },
            Self::DuplicateSet(set) => write!(formatter, "duplicate icon set: {set}"),
        }
    }
}

impl std::error::Error for IconError {}

/// One runtime icon backend. Built-in data sets use [`SetCatalog`]; adapters
/// implement this trait for paths, raster images or other asset shapes.
pub trait IconProvider: Sync {
    fn descriptor(&self) -> &'static IconSetDescriptor;
    fn catalog(&self) -> &'static [IconRecord];
    fn resolve(&self, id: &IconId) -> Result<IconAsset, IconError>;
}

impl IconProvider for SetCatalog {
    fn descriptor(&self) -> &'static IconSetDescriptor {
        self.descriptor
    }

    fn catalog(&self) -> &'static [IconRecord] {
        self.icons
    }

    fn resolve(&self, id: &IconId) -> Result<IconAsset, IconError> {
        if id.set() != self.descriptor.id {
            return Err(IconError::UnknownSet(id.set().to_owned()));
        }

        let style = id.style().or(self.descriptor.default_style);
        let record = self
            .icons
            .iter()
            .find(|record| record.name == id.name() && record.style == style)
            .ok_or_else(|| IconError::UnknownIcon {
                set: id.set().to_owned(),
                name: id.name().to_owned(),
                style: style.map(str::to_owned),
            })?;

        Ok(IconAsset::Svg {
            bytes: record.svg,
            colorful: record.colorful,
        })
    }
}

static PROVIDERS: LazyLock<RwLock<Vec<&'static dyn IconProvider>>> =
    LazyLock::new(|| RwLock::new(Vec::new()));

/// Register a provider once. Re-registering the same provider is a no-op;
/// a different provider claiming an existing set id is rejected.
pub fn register(provider: &'static dyn IconProvider) -> Result<(), IconError> {
    let mut providers = PROVIDERS.write().unwrap_or_else(|error| error.into_inner());
    let set = provider.descriptor().id;
    if let Some(existing) = providers
        .iter()
        .find(|existing| existing.descriptor().id == set)
    {
        return if std::ptr::eq(*existing, provider) {
            Ok(())
        } else {
            Err(IconError::DuplicateSet(set.to_owned()))
        };
    }
    providers.push(provider);
    Ok(())
}

/// A snapshot of every registered provider.
pub fn icon_providers() -> Vec<&'static dyn IconProvider> {
    PROVIDERS
        .read()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
}

/// Resolve an icon through the registered providers.
pub fn resolve(id: &IconId) -> Result<IconAsset, IconError> {
    let provider = icon_providers()
        .into_iter()
        .find(|provider| provider.descriptor().id == id.set())
        .ok_or_else(|| IconError::UnknownSet(id.set().to_owned()))?;
    provider.resolve(id)
}

/// A dynamically resolved icon element.
pub struct AnyIcon {
    asset: Result<IconAsset, IconError>,
    style: StyleRefinement,
}

impl AnyIcon {
    pub fn from_id(id: IconId) -> Self {
        Self {
            asset: resolve(&id),
            style: StyleRefinement::default(),
        }
    }

    pub fn try_from_id(id: IconId) -> Result<Self, IconError> {
        Ok(Self {
            asset: Ok(resolve(&id)?),
            style: StyleRefinement::default(),
        })
    }

    pub fn from_asset(asset: IconAsset) -> Self {
        Self {
            asset: Ok(asset),
            style: StyleRefinement::default(),
        }
    }

    pub fn error(&self) -> Option<&IconError> {
        self.asset.as_ref().err()
    }
}

impl Styled for AnyIcon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AnyIcon {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        match self.asset {
            Ok(asset) => render_asset(asset, self.style, window),
            Err(_) => div().into_any_element(),
        }
    }
}

impl IntoElement for AnyIcon {
    type Element = super::gpui::ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        super::gpui::ViewElement::new(self)
    }
}

fn render_asset(asset: IconAsset, style: StyleRefinement, window: &mut Window) -> AnyElement {
    let text_size = window.text_style().font_size.to_pixels(window.rem_size());
    let has_size = style.size.width.is_some() || style.size.height.is_some();

    match asset {
        IconAsset::Svg { bytes, colorful } if colorful => {
            let image = Image::from_bytes(ImageFormat::Svg, bytes.to_vec());
            img(ImageSource::Image(Arc::new(image)))
                .map(|mut element| {
                    *element.style() = style;
                    element
                })
                .flex_shrink_0()
                .when(!has_size, |element| element.size(text_size))
                .into_any_element()
        }
        IconAsset::Svg { bytes, .. } => {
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
                .data(bytes)
                .into_any_element()
        }
        IconAsset::Path(path) => {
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
                .path(path)
                .into_any_element()
        }
        IconAsset::Render(image) => img(ImageSource::Render(image))
            .map(|mut element| {
                *element.style() = style;
                element
            })
            .flex_shrink_0()
            .when(!has_size, |element| element.size(text_size))
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IconData, IconRecord};

    const SVG: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>";
    static DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
        id: "runtime-test",
        name: "Runtime Test",
        version: "1",
        license: "MIT",
        source: "https://example.com",
        default_style: Some("solid"),
        icon_count: 1,
    };
    static RECORDS: &[IconRecord] = &[IconRecord {
        set: "runtime-test",
        name: "arrow-left",
        category: None,
        style: Some("solid"),
        svg: SVG,
        colorful: false,
    }];
    static PROVIDER: SetCatalog = SetCatalog::new(&DESCRIPTOR, RECORDS);

    #[test]
    fn ids_parse_and_display_with_styles() {
        let id = IconId::parse("runtime-test:arrow-left@solid").unwrap();
        assert_eq!(id.set(), "runtime-test");
        assert_eq!(id.name(), "arrow-left");
        assert_eq!(id.style(), Some("solid"));
        assert_eq!(id.to_string(), "runtime-test:arrow-left@solid");
        assert!(IconId::parse("missing-delimiter").is_err());
    }

    #[test]
    fn set_catalog_resolves_default_style() {
        register(&PROVIDER).unwrap();

        let id = IconId::new("runtime-test", "arrow-left");
        let IconAsset::Svg { bytes, colorful } = resolve(&id).unwrap() else {
            panic!("expected SVG");
        };
        assert_eq!(bytes, SVG);
        assert!(!colorful);
        assert!(AnyIcon::try_from_id(id).is_ok());
    }

    struct PathProvider;

    static PATH_DESCRIPTOR: IconSetDescriptor = IconSetDescriptor {
        id: "path-test",
        name: "Path Test",
        version: "1",
        license: "MIT",
        source: "https://example.com",
        default_style: None,
        icon_count: 0,
    };

    impl IconProvider for PathProvider {
        fn descriptor(&self) -> &'static IconSetDescriptor {
            &PATH_DESCRIPTOR
        }

        fn catalog(&self) -> &'static [IconRecord] {
            &[]
        }

        fn resolve(&self, id: &IconId) -> Result<IconAsset, IconError> {
            if id.set() != PATH_DESCRIPTOR.id {
                return Err(IconError::UnknownSet(id.set().to_owned()));
            }
            Ok(IconAsset::Path("custom/path.svg".into()))
        }
    }

    #[test]
    fn non_svg_provider_uses_the_same_registry() {
        static PROVIDER: PathProvider = PathProvider;
        register(&PROVIDER).unwrap();

        let id = IconId::new("path-test", "anything");
        let IconAsset::Path(path) = resolve(&id).unwrap() else {
            panic!("expected path asset");
        };
        assert_eq!(path.as_ref(), "custom/path.svg");
    }

    #[test]
    fn typed_records_produce_runtime_ids() {
        let record = &RECORDS[0];
        let id = record.id();
        assert_eq!(id.set(), "runtime-test");
        assert_eq!(id.name(), "arrow-left");
        assert_eq!(id.style(), Some("solid"));
        assert_eq!(record.official_name(), "arrow-left");
    }
}
