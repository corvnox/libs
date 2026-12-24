# corvnox-types — build

## Package

- `corvnox-types`, folder `types/`, version `0.1.0`, edition 2024, MSRV `1.100`,
  license `GPL-3.0-or-later`.
- No dependencies (`types/Cargo.toml` has no `[dependencies]`).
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
cargo test -p corvnox-types
cargo clippy -p corvnox-types --all-targets -- -D warnings
```

## Tests

`types/tests/primitives.rs` imports through `corvnox_types` and covers
constructors, defaults, bit flags and truncation, `Attrs` defaults and underline
styles, modifier flags, `ProtocolError` display, and size budgets. Add a
`tests/*.rs` file or extend `primitives.rs`; keep the
`// SPDX-License-Identifier: GPL-3.0-or-later` header. There are no private unit
tests in `src/` and no external test dependencies.

## CI

`libs/.github/workflows/ci.yml` runs the workspace format check, clippy with
`-D warnings`, and `cargo test --workspace` on Rust 1.100.0 for pushes to `main`
and pull requests. `libs/deny.toml` allows only `GPL-3.0-or-later` and ignores
private workspace crates.

## License headers

Source and test files start with
`// SPDX-License-Identifier: GPL-3.0-or-later`. Workspace `LICENSE`/`NOTICE`
cover code; docs are CC BY-SA 4.0.
