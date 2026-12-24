# corvnox-types — requirements

## Functional

- Shared primitives for grid geometry (`CellPos`, `CellSize`, `PixelRect`),
  colors (`Rgb8`, `ColorSpec`), attributes (`AttrFlags`, `UnderlineStyle`,
  `Attrs`), input modifiers (`Modifiers`), and typed errors (`ErrorCode`,
  `ProtocolError`, `Result<T>`).
- `const` constructors and bit-flag operations (`empty`, `insert`, `remove`,
  `contains`, `bits`, `from_bits_truncate`) with deterministic masking of
  undefined bits.
- `ProtocolError` implements `core::error::Error` with stable `"{code}:
  {detail}"` display and static details.
- Every type derives `Clone, Copy, Debug, Default, PartialEq, Eq, Hash`.

## Non-functional

- `#![no_std]` with no allocator and no dependencies (`types/Cargo.toml`).
- Pure functions and plain data: no clocks, environment, filesystem, network,
  randomness, or global state.
- Size budgets enforced by `tests/primitives.rs::primitive_size_budgets`.
- Bilingual English/Spanish docs, at most 100 lines each, valid relative links.

## Security

- `#![forbid(unsafe_code)]` in `types/src/lib.rs`, plus the workspace lint.
- No panics or `unwrap`/`expect` in library code; every method is total.
- No untrusted-input parsing or side effects; the crate only stores and compares
  values. Policy, validation, and screen updates belong to consumers.
- Code GPL-3.0-or-later with SPDX headers; docs CC BY-SA 4.0.

## Compatibility

- Edition 2024, toolchain 1.100.0 pinned in the workspace, MSRV `1.100`.
- `no_std` and allocation-free; usable on any target with `core`.
- Pre-1.0 API (`0.1.0`); breaking changes require coordination with
  `corvnox-text` and future consumers.

## Intentionally not implemented yet

- No SGR/VT attribute parsing or formatting.
- No color resolution, palette lookup, or color-space conversion.
- No grid bounds validation, position/size arithmetic, or rectangle
  intersection helpers.
- No serialization or conversion traits to renderer/OS types.
- No `BitOr`/`BitAnd` operators on `AttrFlags` or `Modifiers`.

## Testing and next steps

- `types/tests/primitives.rs` covers constructors/defaults, flag bits and
  truncation, `Attrs` defaults, modifier flags, error display, and size budgets.
- Next: tests for every public constant and derive, property tests for flag
  truncation/masking, and conversion helpers only when a consumer needs them
  within the no-deps/no-alloc boundary.
