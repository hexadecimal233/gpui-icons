# gpui-icons

Icon crates for [GPUI](https://github.com/zed-industries/gpui), built on
`gpui-kit`.

| Crate | Description |
| --- | --- |
| [`gpui-icons-remix`](crates/remix) | The complete official Remix Icon 4.9.1 set (3229 icons). Depends only on `gpui-kit` with the GPUI backend. |
| [`gpui-icons-preview`](crates/preview) | Searchable desktop preview of the icon set. Not published. Depends on GPUI Component. |

## Preview

```sh
cargo run -p gpui-icons-preview
```

Type in the search field to filter by icon name or category; multiple terms are
matched independently. The header shows how many icons match.
