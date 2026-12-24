# corvnox-types — index

`corvnox-types` (`types/`) is the lowest library in the workspace: shared plain
data and pure helpers for geometry, terminal colors, cell attributes, input
modifier bits, and typed protocol errors.

The crate is `#![no_std]` with no allocator, I/O, OS access, policy, rendering,
parsing, clocks, or third-party dependencies (`types/src/lib.rs:1-22`). Every
item is a small `Copy` data type or a constructor/bit-flag helper.

## Documentation map

- [01-specification.md](01-specification.md) — modules, public API, invariants,
  non-goals, boundaries.
- [02-build.md](02-build.md) — toolchain, commands, tests, license headers.
- [03-usage.md](03-usage.md) — examples for every public type.
- [04-requirements.md](04-requirements.md) — requirements, security,
  compatibility, gaps, next steps.

Spanish: [../es/00-index.md](../es/00-index.md). Workspace index:
[../../../docs/en/00-index.md](../../../docs/en/00-index.md).

## Dependencies and consumers

No dependencies (`types/Cargo.toml` has no `[dependencies]`).
[`corvnox-text`](../../../text/docs/en/00-index.md) imports `ErrorCode`,
`ProtocolError`, and `Result` for cluster intern errors. Future kernel,
renderer, and application layers are intended consumers; none are wired yet.

## Current status

Version `0.1.0`, edition 2024, MSRV 1.100, license `GPL-3.0-or-later`. The
public API is covered by `types/tests/primitives.rs`. The crate is pre-1.0;
breaking changes are still possible.

## License

Code: GPL-3.0-or-later. Documentation: CC BY-SA 4.0.
