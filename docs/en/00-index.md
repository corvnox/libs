# Libraries workspace — index

`libs/` groups the Corvnox Terminal foundation libraries. Each crate has its own
purpose, public API, and tests, and can move to a separate repository under the
same `corvnox-*` package name.

| Folder | Package | Role |
|---|---|---|
| `types/` | `corvnox-types` | Primitive data types shared across layers |
| `text/` | `corvnox-text` | UTF-8 decoding, cell width, cluster interning |
| `vt/` | `corvnox-vt` | Streaming VT parser state machine |

The workspace has no binaries, kernel code, screen state, or third-party
dependencies.

## Documentation map

- [01-architecture.md](01-architecture.md) — crate boundaries, dependency
  direction, RFMT layout, public surface.
- [02-build.md](02-build.md) — toolchain, commands, CI, adding crates and tests,
  license headers.
- [03-usage.md](03-usage.md) — dependencies and combined usage examples.
- [04-requirements.md](04-requirements.md) — requirements, security,
  compatibility, gaps, next steps.

Library docs: [`corvnox-types`](../../types/docs/en/00-index.md),
[`corvnox-text`](../../text/docs/en/00-index.md),
[`corvnox-vt`](../../vt/docs/en/00-index.md).
Spanish: [../es/00-index.md](../es/00-index.md).

## Dependencies and consumers

`corvnox-types` has no dependencies. `corvnox-text` uses `corvnox-types` for
`ProtocolError` and `ErrorCode`; `corvnox-vt` uses `corvnox-text` for
incremental UTF-8 decoding. Future kernel, renderer, and app layers are the
intended consumers; none are wired here yet.

## Current status

All three crates are version `0.1.0`, `#![no_std]`, and
`#![forbid(unsafe_code)]`. They pass `cargo fmt`, `cargo clippy -D warnings`, and
`cargo test` on Rust 1.100.0. The crates are pre-1.0 with small tested APIs.

## License

Code is GPL-3.0-or-later; documentation is CC BY-SA 4.0.
