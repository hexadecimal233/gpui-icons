# gpui-icons-kubai

Kubai Icons line style for [GPUI](https://github.com/zed-industries/gpui), as
data for the shared [`gpui-icons-core`](../core) element. All 1,438 line icons
are bundled.

```rust
use gpui_icons::kubai::KubaiIcon;
use gpui_icons::Icon;

Icon::new(KubaiIcon::ArrowLeft);
```

Each icon is a static SVG generated from the official line definitions with the
source project's `lineStill` renderer. `CATALOG` records retain the official
Kubai category.

The icons are MIT licensed; see [LICENSE-KUBAI](LICENSE-KUBAI).
