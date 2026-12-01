# gpui-icons-remix

Remix Icon for [GPUI](https://github.com/zed-industries/gpui), built on
`gpui-kit`. All official icons are bundled: fill, line, and unpaired logos.

```toml
[dependencies]
gpui-icons-remix = { path = "crates/remix" }
gpui-kit = { version = "0.12", default-features = false, features = ["gpui-pre"] }
```

```rust
use gpui_kit::*;
use gpui_icons_remix::{Icon, IconName};

div()
    .flex()
    .gap_2()
    .child(Icon::new(IconName::PlayCircleFill).size(px(24.)))
    .child(IconName::Heart3Line);
```

`Icon` inherits the surrounding font size and text color. Override them with any
`Styled` method, such as `.size(px(20.))` or `.text_color(cx.theme().primary)`.

## API

| Item | Description |
| --- | --- |
| `IconName` | One variant per official icon, named from the kebab-case file name (`arrow-left-line` becomes `ArrowLeftLine`). |
| `IconName::ALL` | Every icon, in official name order. |
| `IconName::COUNT` | Number of bundled icons. |
| `IconName::name` | Official kebab-case name. |
| `IconName::category` | Official category. |
| `IconName::svg` | Official 24x24 SVG source. |
| `IconName::from_name` | Look up an icon by official name. |
| `Category` | Official categories, with `ALL`, `label`, and `icons`. |

Digit-led names carry an `Icon` prefix because Rust identifiers cannot start
with a digit: `24-hours-line` is `Icon24HoursLine`, `4k-fill` is `Icon4KFill`.

## Assets

`assets/icons` is the unmodified `icons` directory of the official
`remixicon` 4.9.1 npm package; `assets/remixicon-names.txt` lists every official
name from that package. `build.rs` generates the catalog from those files, so
the crate cannot drift from the vendored set.

## License

The Rust code is released under the Remix Icon License 1.0, the license of the
bundled icons. See [LICENSE-REMIX](LICENSE-REMIX) and
https://remixicon.com.
