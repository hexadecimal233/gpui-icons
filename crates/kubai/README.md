# gpui-icons-kubai

Kubai Icons line style for [GPUI](https://github.com/zed-industries/gpui), as
data for the shared [`gpui-icons-core`](https://crates.io/crates/gpui-icons-core)
element. All 1,438 line icons are bundled in four variants.

```toml
[dependencies]
gpui-icons-core = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-core" }
gpui-icons-kubai = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-kubai" }
```

```rust
use gpui_icons_kubai::{KubaiIcon, Kubai, KubaiVariant};
use gpui_icons_core::Icon;

Icon::new(KubaiIcon::ArrowLeft);
Icon::new(Kubai::new(KubaiIcon::ArrowLeft, KubaiVariant::Fill));
```

`KubaiIcon` renders `outline`. `KubaiVariant` provides `Outline`, `LineDuo`,
`Fill` and `SolidTint`; `KubaiVariant::ALL` and `from_name` cover the axis.

Each icon is a static SVG generated from the official line definitions.
`CATALOG` records retain the official Kubai category.

The icons are MIT licensed; see `LICENSE-KUBAI`.
