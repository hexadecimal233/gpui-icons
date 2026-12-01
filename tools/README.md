# Icon upstream tooling

One tool handles every icon set; each crate declares its source in `upstream.json`. There is no per-crate script: adding a set means adding metadata and, when its source layout differs, one installer in `icons.mjs`.

Requires Node.js 24+ (built-in `fetch`, `tar`, and ESM).

```sh
node tools/icons.mjs check              # report pinned vs latest, exit 1 on updates
node tools/icons.mjs update --set remix --to 4.9.1
node tools/icons.mjs update --set kubai --to <commit>
```

`update` downloads the pinned or latest release, verifies npm SHA-512 integrity, regenerates the crate's assets, validates every expected variant, and rewrites the source pin only after validation passes. GitHub updates use a commit SHA; npm updates use the package version and tarball integrity.

After updating, review the diff and run the affected crate's tests.
