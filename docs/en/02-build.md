# Build and test

## Toolchain and edition

- Pinned `1.100.0` in `rust-toolchain.toml`, with `rustfmt`, `clippy`, minimal profile.
- Edition 2024; MSRV `rust-version = "1.100"` in `[workspace.package]`; resolver 3.
- No crates.io dependencies; internal path edges only (`text -> types`, `vt -> text`).

## Commands

Run from `libs/`:

```sh
cargo build --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Per crate:

```sh
cargo test -p corvnox-types
cargo test -p corvnox-text
cargo test -p corvnox-vt
```

## CI

`.github/workflows/ci.yml` runs on pushes to `main` and pull requests with
read-only contents permission on `ubuntu-latest`. It installs Rust 1.100.0 with
`rustfmt` and `clippy`, then runs the format check, clippy with `-D warnings`,
and workspace tests above. Actions are pinned to commit SHAs.

`deny.toml` allows only `GPL-3.0-or-later`, ignores private workspace crates,
denies duplicate versions, and denies yanked advisories. There are no
third-party dependencies to audit.

## Adding a crate

1. Create `libs/<name>/Cargo.toml` with `name = "corvnox-<name>"`; inherit
   `version`, `edition`, `rust-version`, `license`, `repository`; add
   `[lints] workspace = true`.
2. Add `"<name>"` to `members` in `libs/Cargo.toml`.
3. Follow RFMT in `src/`: wiring-only `lib.rs`, responsibility modules, explicit
   re-exports, `#![no_std]` where feasible, `#![forbid(unsafe_code)]`.
4. Put `// SPDX-License-Identifier: GPL-3.0-or-later` in every source and test file.
5. Add an entry to `libs/README.md` and bilingual docs under `<name>/docs/`.

## Adding tests

Integration tests live in `<crate>/tests/*.rs` and import the public API by
package name (`corvnox_types`, `corvnox_text`, `corvnox_vt`). Shared helpers can
live in `<crate>/tests/common/mod.rs`. Unit tests for private items (such as the
width tables) stay in the source file behind `#[cfg(test)] mod tests`. Every
test file carries the GPL SPDX header.

## License headers

Source and test files start with
`// SPDX-License-Identifier: GPL-3.0-or-later`. Workspace `LICENSE` and `NOTICE`
cover code; documentation is CC BY-SA 4.0.
