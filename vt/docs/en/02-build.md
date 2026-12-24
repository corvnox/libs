# corvnox-vt — build

## Package

- `corvnox-vt`, folder `vt/`, version `0.1.0`, edition 2024, MSRV `1.100`,
  license `GPL-3.0-or-later`.
- Dependency: `corvnox-text = { path = "../text" }`; transitively
  `corvnox-types`; no third-party crates.
- `#![no_std]` with `extern crate alloc` (`Vec` for params, intermediates, OSC).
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
cargo test -p corvnox-vt
cargo clippy -p corvnox-vt --all-targets -- -D warnings
```

## Tests

`vt/tests/common/mod.rs` defines `Event`, `RecordingSink`, and helpers `run`,
`run_default`, `run_bytewise`, `run_chunks`, `run_unchunked`. Suites:

- `csi.rs` — private markers, params/subparams, separators, clamping, overflow
  ignore-until-final, CAN/SUB aborts, ESC restart, inline controls/DEL/non-ASCII,
  malformed sequences, intermediate cap.
- `escape.rs` — final bytes, intermediates and cap, ST, CAN/SUB, ESC restart,
  inline controls/ignored bytes, SOS/PM draining.
- `osc.rs` — BEL/ST termination, number saturation and `;` requirement, raw
  UTF-8/binary payloads, overflow discard, abort/reprocess.
- `dcs.rs` — clean hook/put/unhook, CAN/SUB abort, cap overflow abort, malformed
  header ignore, ESC reparse, cross-chunk ST, `reset` abort.
- `apc.rs` — start/puts/end on ST, cap abort suppressing end, CAN/SUB abort, ESC
  reprocessing, `reset` abort.
- `utf8.rs` — ASCII/controls/DEL, every multibyte split boundary, invalid
  sequences to `U+FFFD`, pending UTF-8 then control/ESC, mixed-stream chunk
  invariance, `reset` clearing state and decoder.
- `fuzz.rs` — deterministic LCG over hostile/random bytes (3,000 iterations)
  comparing unchunked, byte-wise, random-chunk, and fixed-chunk runs under
  default and tight limits; no panic and no chunking dependence.

Add tests as `tests/<area>.rs` with `mod common;` when reusing the sink; keep the
`// SPDX-License-Identifier: GPL-3.0-or-later` header.

## CI and license

`libs/.github/workflows/ci.yml` runs format, clippy `-D warnings`, and workspace
tests on Rust 1.100.0 for pushes to `main` and pull requests. Every source and
test file carries `// SPDX-License-Identifier: GPL-3.0-or-later`; workspace
`LICENSE`/`NOTICE` cover code, docs are CC BY-SA 4.0.
