# gpui-icons-remix

Remix Icon 4.9.1 for [GPUI](https://github.com/zed-industries/gpui), as data for
the shared [`gpui-icons-core`](https://crates.io/crates/gpui-icons-core) element. All 3,229 official icons are
bundled.

```toml
[dependencies]
gpui-icons-core = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-core" }
gpui-icons-remix = { git = "https://github.com/hexadecimal233/gpui-icons.git", package = "gpui-icons-remix" }
```

```rust
use gpui_icons_remix::RemixIcon;
use gpui_icons_core::Icon;

Icon::new(RemixIcon::ArrowLeftLine).size(px(24.));
```

## API

| Item | Description |
| --- | --- |
| `RemixIcon` | One variant per official icon, named from the kebab-case file name (`arrow-left-line` becomes `ArrowLeftLine`). |
| `RemixIcon::ALL` | Every icon, in official name order. |
| `RemixIcon::COUNT` | Number of bundled icons. |
| `RemixIcon::name` | Official kebab-case name. |
| `RemixIcon::category` | Official category. |
| `RemixIcon::svg` | Official 24x24 SVG source. |
| `RemixIcon::from_name` | Look up an icon by official name. |
| `CATEGORIES` | Official category names. |
| `CATALOG` | All icons as `IconRecord` values, for search and enumeration. |

Digit-led segments carry an `N` prefix because Rust identifiers cannot start
with a digit: `24-hours-line` is `N24HoursLine`, `4k-fill` is `N4kFill`.
Segments that begin with digits are prefixed individually, so official aliases
such as `arrow-down-0-1` and `arrow-down-01` stay distinct.

## Assets

`assets/icons` is the official `remixicon` 4.9.1 `icons` directory;
`assets/remixicon-names.txt` lists every official name.

## License

The bundled icons are licensed under the Remix Icon License 1.0. See
`LICENSE-REMIX` and https://remixicon.com.
