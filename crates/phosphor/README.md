# gpui-icons-phosphor

Phosphor Icons 2.1.1 for [GPUI](https://github.com/zed-industries/gpui), as data
for the shared [`gpui-icons-core`](https://crates.io/crates/gpui-icons-core) element. All 1,512 icons and all six
variants are bundled.

```rust
use gpui_icons::phosphor::{Phosphor, PhosphorIcon, Variant};
use gpui_icons::Icon;

div()
    .child(Icon::new(PhosphorIcon::Acorn))
    .child(Icon::new(Phosphor::new(PhosphorIcon::Acorn, Variant::Duotone)));
```

`PhosphorIcon` renders at the regular variant. `Variant` provides `Thin`, `Light`,
`Regular`, `Bold`, `Fill` and `Duotone`; `Variant::ALL` and `Variant::from_name`
cover the full axis. `CATALOG` contains all 9,072 icon/variant records.

The icons are MIT licensed; see `LICENSE-PHOSPHOR`.
