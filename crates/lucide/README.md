# gpui-icons-lucide

Lucide 1.85.0 for [GPUI](https://github.com/zed-industries/gpui), as data for
the shared [`gpui-icons-core`](https://crates.io/crates/gpui-icons-core) element. All 2,490 official icons are
bundled.

```toml
[dependencies]
gpui-icons-core = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-core" }
gpui-icons-lucide = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-lucide" }
```

```rust
use gpui_icons_lucide::LucideIcon;
use gpui_icons_core::Icon;

Icon::new(LucideIcon::ArrowLeft);
```

`LucideIcon` exposes `ALL`, `COUNT`, `name`, `svg`, and `from_name`. Every
official file remains a distinct icon.

The icons are ISC licensed; see `LICENSE-LUCIDE`.
