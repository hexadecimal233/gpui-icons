# gpui-icons-phosphor

Phosphor Icons 2.1.1 for [GPUI](https://github.com/zed-industries/gpui), as data
for the shared [`gpui-icons-core`](https://crates.io/crates/gpui-icons-core) element. All 1,512 icons and all six
variants are bundled.

```toml
[dependencies]
gpui-icons-core = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-core" }
gpui-icons-phosphor = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-phosphor" }
```

```rust
use gpui_icons_phosphor::{Phosphor, PhosphorIcon, PhosphorVariant};
use gpui_icons_core::Icon;

div()
    .child(Icon::new(PhosphorIcon::Acorn))
    .child(Icon::new(Phosphor::new(PhosphorIcon::Acorn, PhosphorVariant::Duotone)));
```

`PhosphorIcon` renders at the regular variant. `PhosphorVariant` provides `Thin`, `Light`,
`Regular`, `Bold`, `Fill` and `Duotone`; `PhosphorVariant::ALL` and `PhosphorVariant::from_name`
cover the full axis. `CATALOG` contains all 9,072 icon/variant records.

The icons are MIT licensed; see `LICENSE-PHOSPHOR`.
