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
