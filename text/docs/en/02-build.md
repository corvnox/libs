# corvnox-text — build

## Package

- `corvnox-text`, folder `text/`, version `0.1.0`, edition 2024, MSRV `1.100`,
  license `GPL-3.0-or-later`.
- Dependency: `corvnox-types = { path = "../types" }`; no third-party crates.
- `#![no_std]` with `extern crate alloc` (`String`, `Vec`, `BTreeMap`).
- Inherits `[lints] workspace = true` (`unsafe_code = "forbid"`, `clippy::all =
  "warn"`).
- Toolchain `1.100.0` pinned in `libs/rust-toolchain.toml` with `rustfmt` and
  `clippy`.

## Commands

From `libs/`:

```sh
cargo build --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Only this crate:

```sh
cargo test -p corvnox-text
cargo clippy -p corvnox-text --all-targets -- -D warnings
```

## Tests

- `text/tests/utf8.rs` exercises multibyte decoding at every split boundary,
  mixed ASCII/multibyte streams, invalid leads/continuations/overlong/surrogate/
  out-of-range input, and recovery after incomplete sequences.
- `text/tests/width.rs` checks ASCII/CJK/fullwidth/emoji/format/control widths,
  keycap/tag/VS zero-width scalars, and emoji-modifier classification.
- `text/tests/cluster.rs` and `text/tests/sequences.rs` cover combining, ZWJ,
  VS16/VS15, emoji skin-tone modifiers, keycaps, tag flags, regional-indicator
  pairs, table deduplication, and the 64-byte UTF-8 cap.
- `text/tests/deterministic.rs` runs deterministic pseudo-random property-style
  checks for decoder split invariance and bounded cluster pushes/rejections.
- `text/src/tables/width.rs` has private unit tests for sorted, disjoint tables
  and keycap/tag/format/modifier range coverage.
- Add integration tests in `tests/*.rs` (`mod common;` only for shared helpers)
  and keep the `// SPDX-License-Identifier: GPL-3.0-or-later` header.

## CI and license

`libs/.github/workflows/ci.yml` runs format, clippy `-D warnings`, and workspace
tests on Rust 1.100.0 for pushes to `main` and pull requests. Every source and
test file carries `// SPDX-License-Identifier: GPL-3.0-or-later`; workspace
`LICENSE`/`NOTICE` cover code, docs are CC BY-SA 4.0.
