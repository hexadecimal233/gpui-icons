# gpui-icons-kubai

Kubai Icons line style for [GPUI](https://github.com/zed-industries/gpui), as
data for the shared [`gpui-icons-core`](https://crates.io/crates/gpui-icons-core)
element. All 1,438 line icons are bundled in four variants.

```rust
use gpui_icons::kubai::{KubaiIcon, KubaiLine, KubaiVariant};
use gpui_icons::Icon;

Icon::new(KubaiIcon::ArrowLeft);
Icon::new(KubaiLine::new(KubaiIcon::ArrowLeft, KubaiVariant::Fill));
```

`KubaiIcon` renders `outline`. `KubaiVariant` provides `Outline`, `LineDuo`,
`Fill` and `SolidTint`; `KubaiVariant::ALL` and `from_name` cover the axis.

Each icon is a static SVG generated from the official line definitions.
`CATALOG` records retain the official Kubai category.

The icons are MIT licensed; see `LICENSE-KUBAI`.
