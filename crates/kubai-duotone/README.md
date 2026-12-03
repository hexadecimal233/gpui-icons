# gpui-icons-kubai-duotone

Kubai Icons duotone style for [GPUI](https://github.com/zed-industries/gpui), as
data for the shared [`gpui-icons-core`](https://crates.io/crates/gpui-icons-core)
element. All 802 duotone icons are bundled.

```toml
[dependencies]
gpui-icons-core = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-core" }
gpui-icons-kubai-duotone = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-kubai-duotone" }
```

```rust
use gpui_icons_kubai_duotone::KubaiDuotoneIcon;
use gpui_icons_core::Icon;

Icon::new(KubaiDuotoneIcon::Lock);
```

The icons are MIT licensed; see `LICENSE-KUBAI`.
