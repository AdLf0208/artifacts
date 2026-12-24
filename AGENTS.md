# Working on this native Horizon mod (SDK layout, 2026-11-18)

> **Build/test is hosted only:** use `ports/tools/gh-slice.sh` (`test/github-actions-<mod>`);
> the workflow runs fmt/clippy/test, package x2 + check/fits + e2e and uploads `hmod-package-<runid>`;
> `mirror` deploys the `.hmod`. Do not run local cargo/build/test/e2e; see `../_shared/github-actions-pipeline.md`.

This port is **one flat SDK package**: `horizon-mod.toml` + `Cargo.toml` + `src/lib.rs`
(the one `impl Hooks`) + `src/runtime.rs` (the pure logic and its tests) + `assets/` +
`data/`. The launcher compiles it against the build `[native]` pins; `.horizon/sdk/` is
fetched per clone and never packed.

- **`src/lib.rs` is glue only**: the item keys, the config file, the two host writes
  (attribute modifiers, an equipment move) and the damage hook. No numbers belong here.

- Comments explain *why*; behaviour belongs in `runtime.rs` and its tests.

## Validate

Do not modify the pinned Horizon or horizon-mixins checkouts, do not commit `.horizon/`,
`target/` or `Cargo.lock`, and keep the delivered `artifacts.hmod` in this directory (never
in `target/`). Keep validation claims and the supported revisions honest.
