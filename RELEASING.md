# Releasing

Publish in dependency order. All publishable crates use the workspace version
(`0.1.0`), and path dependencies also carry that version.

```sh
cargo publish -p gpui-icons-build   # build-time generator
cargo publish -p gpui-icons-core    # shared element and catalog
cargo publish -p gpui-icons-remix
cargo publish -p gpui-icons-phosphor
cargo publish -p gpui-icons-lucide
cargo publish -p gpui-icons-kubai
cargo publish -p gpui-icons-kubai-duotone
cargo publish -p gpui-icons-kubai-layered
cargo publish -p gpui-icons          # umbrella: depends on the sets above
```

`gpui-icons-preview` is `publish = false`.

`cargo package --no-verify` succeeds locally for `gpui-icons-build` and
`gpui-icons-core`. Set crates and the umbrella can only be packaged after their
dependencies exist on the registry; Cargo resolves path dependencies by their
published version during packaging.
