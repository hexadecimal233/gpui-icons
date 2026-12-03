# gpui-icons-kubai-layered

Kubai Icons layered style for [GPUI](https://github.com/zed-industries/gpui), as
data for the shared [`gpui-icons-core`](https://crates.io/crates/gpui-icons-core)
element. All 3,105 layered icons are bundled in two variants.

```toml
[dependencies]
gpui-icons-core = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-core" }
gpui-icons-kubai-layered = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-kubai-layered" }
```

```rust
use gpui_icons_kubai_layered::{KubaiLayered, KubaiLayeredIcon, KubaiLayeredVariant};
use gpui_icons_core::Icon;

Icon::new(KubaiLayeredIcon::Abacus);
Icon::new(KubaiLayered::new(KubaiLayeredIcon::Abacus, KubaiLayeredVariant::Soft));
```

`KubaiLayeredIcon` renders `color`; `KubaiLayeredVariant` provides `Color` and
`Soft`.

The icons are MIT licensed; see `LICENSE-KUBAI`.
