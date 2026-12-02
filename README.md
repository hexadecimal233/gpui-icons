# gpui-icons

GPUI icon sets sharing one element and one catalog model.

| Crate | Icons | Description |
| --- | ---: | --- |
| [`gpui-icons`](crates/all) | feature-gated | One entry point for every enabled set. |
| [`gpui-icons-core`](crates/core) | — | Shared `Icon` element, catalog records, search and validation. |
| [`gpui-icons-remix`](crates/remix) | 3,229 | Official Remix Icon 4.9.1. |
| [`gpui-icons-phosphor`](crates/phosphor) | 1,512 × 6 | Official Phosphor 2.1.1, every variant. |
| [`gpui-icons-lucide`](crates/lucide) | 2,490 | Official Lucide 1.85.0. |
| [`gpui-icons-kubai`](crates/kubai) | 1,438 × 4 | Kubai Icons line: outline, line-duo, fill, solid-tint. |
| [`gpui-icons-kubai-duotone`](crates/kubai-duotone) | 802 | Kubai Icons duotone. |
| [`gpui-icons-kubai-layered`](crates/kubai-layered) | 3,105 × 2 | Kubai Icons layered: color, soft. |
| [`gpui-icons-preview`](crates/preview) | — | Searchable browser for every set. Not published. |

## Usage

```toml
[dependencies]
gpui-icons = { path = "crates/all", features = ["remix", "phosphor", "lucide", "kubai"] }
```

```rust
use gpui_icons::remix::RemixIcon;
use gpui_icons::phosphor::{Phosphor, PhosphorIcon, PhosphorVariant};
use gpui_icons::Icon;

div()
    .child(Icon::new(RemixIcon::ArrowLeftLine).size(px(24.)))
    .child(Icon::new(PhosphorIcon::Acorn))
    .child(Icon::new(Phosphor::new(
        PhosphorIcon::Acorn,
        PhosphorVariant::Bold,
    )));
```

Sets are Cargo features: `remix`, `phosphor`, `lucide`, `kubai`,
`kubai-duotone`, `kubai-layered`, or `all`. `gpui-icons` enables only `remix`
by default, so an application does not embed every catalog unless it asks for
it.

## API

`Icon::new` takes any `IconData`; `Icon` itself is the only renderer.

```rust
use gpui_icons::{
    remix::RemixIcon,
    phosphor::{Phosphor, PhosphorIcon, PhosphorVariant},
    Icon, IconData,
};
use gpui_kit::*;

// Style with the normal Styled methods.
let icon = Icon::new(RemixIcon::ArrowLeftLine).size(px(24.));

// Or render the key directly as a child.
div().child(PhosphorIcon::Acorn);

// Look up by official name and read the catalog metadata.
let heart = RemixIcon::from_name("heart-3-line").unwrap();
assert_eq!(heart.name(), "heart-3-line");
assert_eq!(heart.category(), Some("Health & Medical"));
let _svg = heart.svg();

// Pair a Phosphor name with a visual variant.
let bold = Phosphor::new(PhosphorIcon::Acorn, PhosphorVariant::Bold);
assert_eq!(bold.variant(), PhosphorVariant::Bold);
assert_eq!(bold.style(), Some("bold"));
```

| Item | Methods / fields |
| --- | --- |
| `Icon<D>` | `new`, `data`, `with_data`; all `Styled` methods; `IntoElement` |
| `IconData` | `official_name`, `category`, `style`, `svg` |
| `RemixIcon` / `LucideIcon` / `KubaiDuotoneIcon` | `ALL`, `COUNT`, `name`, `category`, `style`, `svg`, `from_name` |
| `KubaiIcon` | `ALL`, `COUNT`, `name`, `category`, `svg`, `from_name`; renders `KubaiVariant::Outline` |
| `KubaiVariant` | `ALL`, `COUNT`, `label`, `from_name`; `Outline`, `LineDuo`, `Fill`, `SolidTint` |
| `Kubai` | `new(icon, variant)`, `name`, `variant`, `svg` |
| `KubaiLayeredIcon` | `ALL`, `COUNT`, `name`, `category`, `svg`, `from_name`; renders `KubaiLayeredVariant::Color` |
| `KubaiLayeredVariant` | `ALL`, `COUNT`, `label`, `from_name`; `Color`, `Soft` |
| `KubaiLayered` | `new(icon, variant)`, `name`, `variant`, `svg` |
| `PhosphorIcon` | `ALL`, `COUNT`, `name`, `svg`, `from_name`; renders `PhosphorVariant::Regular` |
| `PhosphorVariant` | `ALL`, `COUNT`, `label`, `from_name`; `Thin`, `Light`, `Regular`, `Bold`, `Fill`, `Duotone` |
| `Phosphor` | `new(icon, variant)`, `name`, `variant`, `svg` |
| `CATALOG` | `&[IconRecord]`; `record.matches(query)` searches name, category, style and set id |

## GPUI backend

Every icon crate defaults to `gpui-pre` and exposes `gpui-fast`. To build
fast-only, disable defaults on the icon crates and enable fast:

```toml
[dependencies]
gpui-icons = { path = "crates/all", default-features = false, features = ["all", "gpui-fast"] }
# Your application already needs gpui-kit for `application()`/`init()`:
gpui-kit = { version = "0.12", default-features = false, features = ["gpui-fast", "component", "assets"] }
```

```sh
cargo run -p gpui-icons-preview --no-default-features --features gpui-fast
```

Leaving the defaults on also compiles with a fast `gpui-kit`, but builds the
pre backend as well. Icons render from embedded SVG data through the shared
`Icon` element. For GPUI Component widgets, enable a set's `icon-named`
feature; see [gpui-kit interop](crates/all/README.md#gpui-kit-interop).

## Preview

```sh
cargo run -p gpui-icons-preview
```

The preview searches names, categories, set ids and style values across all
enabled sets, with per-set filters and a virtualized grid.
