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

Every set crate depends on `gpui-icons-core` only. It contributes generated data
— an enum plus a `CATALOG` table — while the common crate owns rendering,
styling, search, element conversion and validation. Only the preview crate
depends on GPUI Component.

## Preview

```sh
cargo run -p gpui-icons-preview
```

The preview searches names, categories, set ids and style values across all
enabled sets, with per-set filters and a virtualized grid.
