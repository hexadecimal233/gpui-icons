# gpui-icons-core

Shared base for the `gpui-icons` sets: the single `Icon` element, `IconData`,
`IconRecord`, catalog search and validation.

```rust
use gpui_icons_core::Icon;
use gpui_icons_remix::RemixIcon;

div().child(Icon::new(RemixIcon::ArrowLeftLine));
```

The crate defaults to the `gpui-pre` backend and exposes `gpui-fast`.
