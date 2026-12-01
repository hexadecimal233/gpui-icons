# gpui-icons-core

Shared base for the `gpui-icons` sets: the single `Icon` element, `IconData`,
`IconRecord`, catalog search and validation.

```rust
use gpui_icons_core::{Icon, IconRecord};

let record: &'static IconRecord = &CATALOG[0];
div().child(Icon::new(record));
```

The crate defaults to the `gpui-pre` backend and exposes `gpui-fast`; set crates
forward both, and an application can disable defaults to build fast-only.
