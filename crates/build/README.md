# gpui-icons-build

Build-time generator shared by the `gpui-icons-*` set crates.

It scans a crate's vendored SVG directory, checks it against the official name
manifest, and writes the set enum and `CATALOG` table into `OUT_DIR`. It has no
runtime API and is only used from `build.rs`.

The set id alone determines every public type name: `<Set>Icon` for the icon
enum, `<Set>Variant` for a style axis, and `<Set>` for a variant wrapper.
