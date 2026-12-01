# gpui-icons

GPUI icon sets sharing one element and one catalog model.

| Crate | Icons | Description |
| --- | ---: | --- |
| [`gpui-icons`](crates/all) | feature-gated | One entry point for every enabled set. |
| [`gpui-icons-core`](crates/core) | — | Shared `Icon` element, catalog records, search and validation. |
| [`gpui-icons-remix`](crates/remix) | 3,229 | Official Remix Icon 4.9.1. |
| [`gpui-icons-phosphor`](crates/phosphor) | 1,512 × 6 | Official Phosphor 2.1.1, every weight. |
| [`gpui-icons-lucide`](crates/lucide) | 2,490 | Official Lucide 1.85.0. |
| [`gpui-icons-kubai`](crates/kubai) | 1,438 | Kubai Icons line style. |
| [`gpui-icons-preview`](crates/preview) | — | Searchable browser for every set. Not published. |

## Usage

```toml
[dependencies]
gpui-icons = { path = "crates/all", features = ["remix", "phosphor", "lucide", "kubai"] }
```

```rust
use gpui_icons::remix::RemixIcon;
use gpui_icons::phosphor::{Phosphor, PhosphorIcon, Weight};
use gpui_icons::Icon;

div()
    .child(Icon::new(RemixIcon::ArrowLeftLine).size(px(24.)))
    .child(Icon::new(PhosphorIcon::Acorn))
    .child(Icon::new(Phosphor::new(PhosphorIcon::Acorn, Weight::Bold)));
```

Sets are Cargo features: `remix`, `phosphor`, `lucide`, `kubai`, or `all`.
`gpui-icons` enables only `remix` by default, so an application does not embed
every catalog unless it asks for it.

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
pre backend as well. The icon crates never select GPUI Component; only the
preview does. That also means the library does not implement GPUI Component's
`IconNamed` path trait: icons render from embedded SVG data through the shared
`Icon` element, and `CATALOG` exposes names, categories, styles and bytes.

Every set crate depends on `gpui-icons-core` only. It contributes generated data
— an enum plus a `CATALOG` table — while the common crate owns rendering,
styling, search, element conversion and validation.

## Preview

```sh
cargo run -p gpui-icons-preview
```

The preview searches names, categories, set ids and style values across all
enabled sets, with per-set filters and a virtualized grid.

## Reports

Research notes live under `.workspace/` and are intentionally untracked.
