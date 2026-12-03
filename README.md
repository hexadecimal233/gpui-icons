# gpui-icons

GPUI icon sets sharing one element, catalog and runtime provider registry.

| Crate | Icons | Description |
| --- | ---: | --- |
| [`gpui-icons-core`](crates/core) | — | Shared `Icon`, catalog, provider registry and runtime resolution. |
| [`gpui-icons-remix`](crates/remix) | 3,229 | Official Remix Icon 4.9.1. |
| [`gpui-icons-phosphor`](crates/phosphor) | 1,512 × 6 | Official Phosphor 2.1.1, every variant. |
| [`gpui-icons-lucide`](crates/lucide) | 2,490 | Official Lucide 1.85.0. |
| [`gpui-icons-kubai`](crates/kubai) | 1,438 × 4 | Kubai Icons line: outline, line-duo, fill, solid-tint. |
| [`gpui-icons-kubai-duotone`](crates/kubai-duotone) | 802 | Kubai Icons duotone. |
| [`gpui-icons-kubai-layered`](crates/kubai-layered) | 3,105 × 2 | Kubai Icons layered: color, soft. |
| [`gpui-icons-preview`](crates/preview) | — | Searchable browser for every registered set. Not published. |

## Usage

```toml
[dependencies]
gpui-icons-core = { path = "crates/core" }
gpui-icons-remix = { path = "crates/remix" }
```

Typed icons construct directly:

```rust
use gpui_icons_core::Icon;
use gpui_icons_remix::RemixIcon;

div().child(Icon::new(RemixIcon::ArrowLeftLine).size(px(24.)));
```

Phosphor and Kubai select a variant with their set wrapper:

```rust
use gpui_icons_core::Icon;
use gpui_icons_phosphor::{Phosphor, PhosphorIcon, PhosphorVariant};

Icon::new(Phosphor::new(
    PhosphorIcon::Acorn,
    PhosphorVariant::Bold,
));
```

## Runtime ids and providers

Each set exposes a static `PROVIDER`. Register the providers an application
uses, then resolve icons by id:

```rust
use gpui_icons_core::{AnyIcon, IconId, register};
use gpui_icons_remix::PROVIDER;

register(&PROVIDER).unwrap();

let id = IconId::parse("remix:arrow-left-line").unwrap();
let icon = AnyIcon::from_id(id);
```

`IconId` accepts `set:name` or `set/name`, plus an optional `@style`.
`AnyIcon::from_id` renders empty on failure; `AnyIcon::try_from_id` returns the
error instead.

A third-party set implements `IconProvider`:

```rust
use gpui_icons_core::{IconAsset, IconError, IconId, IconProvider, IconRecord, IconSetDescriptor};

struct MyIcons;

impl IconProvider for MyIcons {
    fn descriptor(&self) -> &'static IconSetDescriptor { /* ... */ }
    fn catalog(&self) -> &'static [IconRecord] { /* ... */ }
    fn resolve(&self, id: &IconId) -> Result<IconAsset, IconError> { /* ... */ }
}
```

Register it with `register(&MY_ICONS)`. The core crate does not need to know
about the set.

## API

| Item | Description |
| --- | --- |
| `Icon<D>` | Typed icon element for any `IconData`. |
| `AnyIcon` | Runtime element resolved from `IconId`. |
| `IconId` | `set`, `name` and optional `style`; parse and display. |
| `IconKey` | Converts a typed icon into an `IconId`. |
| `IconProvider` | Descriptor, catalog and resolution for one set. |
| `IconAsset` | Embedded SVG, asset path, or pre-rendered image. |
| `IconAssets` | Top-level `AssetSource` for registered embedded SVGs. |
| `IconNamed` | `gpui-kit-assets` interop, implemented for `IconId`. |
| `register` / `icon_providers` / `resolve` | Provider registry. |
| `IconRecord` | Name, category, style, SVG and color flag. |
| `CATALOG` | Searchable records for one set. |

## GPUI backend

Every set crate defaults to `gpui-pre` and exposes `gpui-fast`. To build
fast-only, disable defaults on the set crates and enable fast:

```toml
[dependencies]
gpui-icons-core = { path = "crates/core", default-features = false }
gpui-icons-remix = { path = "crates/remix", default-features = false, features = ["gpui-fast"] }
gpui-kit = { version = "0.12", default-features = false, features = ["gpui-fast", "component", "assets"] }
```

```sh
cargo run -p gpui-icons-preview --no-default-features --features gpui-fast
```

## gpui-kit interop

Enable the core `icon-named` feature to get `IconAssets` and an `IconNamed`
implementation for `IconId`:

```toml
gpui-icons-core = { path = "crates/core", features = ["icon-named"] }
gpui-icons-phosphor = { path = "crates/phosphor" }
gpui-kit = { version = "0.12", features = ["component", "assets"] }
```

```rust
use gpui_icons_core::{IconAssets, register};
use gpui_icons_phosphor::PROVIDER;

register(&PROVIDER).unwrap();

gpui_kit::application()
    .with_assets(IconAssets)
    .run(|cx| {
        gpui_kit::init(cx);
        // Button::new("save").icon(
        //     gpui_icons_core::IconId::parse("phosphor:acorn").unwrap()
        // )
    });
```

For a direct typed icon in a component, also enable that set's `icon-named`
feature:

```toml
gpui-icons-phosphor = { path = "crates/phosphor", features = ["icon-named"] }
```

```rust
// Button::new("save").icon(gpui_icons_phosphor::PhosphorIcon::Acorn)
```

`IconAssets` serves embedded SVGs from every registered provider. Providers
that return `IconAsset::Path` or `IconAsset::Render` need their own asset
source.

## Preview

```sh
cargo run -p gpui-icons-preview
```

The preview searches names, categories, set ids and style values across every
registered set, with per-set filters and a virtualized grid.
