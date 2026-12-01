# gpui-icons-build

Build-time generator shared by `gpui-icons-remix`, `gpui-icons-phosphor`,
`gpui-icons-lucide` and `gpui-icons-kubai`.

It scans a crate's vendored SVG directory, checks it against the official name
manifest, and writes the set enum and `CATALOG` table into `OUT_DIR`. It has no
runtime API and is only used from `build.rs`.
