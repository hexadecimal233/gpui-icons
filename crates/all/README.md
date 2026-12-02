# gpui-icons

One entry point for GPUI icon sets. The shared element and data model live in
[`gpui-icons-core`](https://crates.io/crates/gpui-icons-core); each set is a feature.

```toml
[dependencies]
gpui-icons = { path = "crates/all", features = ["remix", "phosphor", "lucide", "kubai"] }
```

```rust
use gpui_icons::{remix::RemixIcon, Icon};

div().child(Icon::new(RemixIcon::ArrowLeftLine));
```

Features: `remix` (default), `phosphor`, `lucide`, `kubai`, and `all`.
`catalog_sets()` returns the descriptor and catalog of every enabled set.

## gpui-kit interop

Enable one set's `*-icon-named` feature to implement `gpui-kit-assets`'s
`IconNamed` and expose that set's `ASSETS` source:

```toml
gpui-icons = {
    path = "../all",
    features = ["remix", "remix-icon-named"],
}
```

```rust
gpui_kit::application()
    .with_assets(gpui_icons::remix::ASSETS)
    .run(|cx| {
        gpui_kit::init(cx);
        // Button::new("save").icon(gpui_icons::remix::RemixIcon::SaveLine)
    });
```

The per-set features are `remix-icon-named`, `phosphor-icon-named`,
`lucide-icon-named`, `kubai-icon-named`, `kubai-duotone-icon-named`, and
`kubai-layered-icon-named`. `icon-named` enables all six. `icon-named` turns on
`gpui-kit/assets`; it does not turn on `gpui-kit/component`.

