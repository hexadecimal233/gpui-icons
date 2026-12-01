# gpui-icons-lucide

Lucide 1.85.0 for [GPUI](https://github.com/zed-industries/gpui), as data for
the shared [`gpui-icons-core`](https://crates.io/crates/gpui-icons-core) element. All 2,490 official icons are
bundled.

```rust
use gpui_icons::lucide::LucideIcon;
use gpui_icons::Icon;

Icon::new(LucideIcon::ArrowLeft);
```

`LucideIcon` exposes `ALL`, `COUNT`, `name`, `svg`, and `from_name`. Aliases that
would otherwise collapse to the same Rust identifier are disambiguated by the
common naming rule instead of being dropped.

The icons are ISC licensed; see `LICENSE-LUCIDE`.
