# Workspace architecture

The dependencies form a one-way chain:

```text
corvnox-types  <--  corvnox-text  <--  corvnox-vt
```

There are no cycles, upward imports, kernel/renderer/OS imports, or third-party
dependencies.

## Crate responsibilities

- **`corvnox-types`** (`types/src/lib.rs`): plain data and pure helpers for
  geometry, colors, cell attributes, modifiers, and typed protocol errors.
  `#![no_std]`, no allocator, no dependencies, no I/O or policy.
- **`corvnox-text`** (`text/src/lib.rs`): byte-at-a-time UTF-8 decoding,
  conservative scalar/range cell widths, and grapheme-like clusters with stable
  interning, including emoji-modifier, keycap, tag, and ZWJ join rules.
  `#![no_std]` with `alloc`; depends only on `corvnox-types`.
- **`corvnox-vt`** (`vt/src/lib.rs`): a bounded, chunk-independent streaming VT
  parser that emits callbacks through `Perform`. Holds no screen state, does no
  I/O, and depends only on `corvnox-text`.

The root `Cargo.toml` sets resolver 3, edition 2024, MSRV 1.100, version
`0.1.0`, license `GPL-3.0-or-later`, and workspace lints `unsafe_code =
"forbid"` plus `clippy::all = "warn"`.

## Module layout (RFMT)

Each crate follows the Responsibility-First Modular Tree standard (parent
repository: `docs/en/40-standards/05-code-structure.md`):

- `src/lib.rs` is wiring only: `#![no_std]`, crate docs, `mod` declarations,
  explicit `pub use` re-exports.
- Top-level modules are named for content:
  - `types`: `attrs`, `color`, `error`, `geometry`, `input`.
  - `text`: `utf8`, `width`, `cluster`, plus private `tables/width`.
  - `vt`: `limits`, `params`, `perform`, and `parser/` with `parser.rs`,
    `state.rs`, `control.rs`, `csi.rs`, and `strings/` (`osc.rs`, `dcs.rs`,
    `dcs_payload.rs`, `apc.rs`, `sospm.rs`).
- `mod.rs` files only wire children (`parser/mod.rs`, `strings/mod.rs`,
  `tables/mod.rs`).
- Visibility is minimal: private by default, `pub(super)`/`pub(crate)` across
  boundaries, `pub` only for intended API.

## Public surface

- `corvnox-types`: `AttrFlags`, `UnderlineStyle`, `Attrs`, `Rgb8`, `ColorSpec`,
  `ErrorCode`, `ProtocolError`, `Result<T>`, `CellPos`, `CellSize`, `PixelRect`,
  `Modifiers`.
- `corvnox-text`: `Utf8Decoder`, `Utf8Step`, `Cluster`, `ClusterTable`,
  `char_width`, `is_zero_width`, `is_emoji_modifier`,
  `is_regional_indicator`.
- `corvnox-vt`: `Parser`, `ParserLimits`, `Params`, `Param`, `Perform`.

Shared errors flow upward from `corvnox-types`; `corvnox-text` uses them for
cluster interning, and `corvnox-vt` re-exports only parser concepts.

## Invariants and boundaries

- Workspace lint and each crate forbid `unsafe`; error paths are typed values,
  and library code does not panic or `unwrap` on untrusted input.
- `types` stays allocation-free; `text` and `vt` use `alloc`.
- `vt` interprets no protocol policy: clipboard, links, DECRQCRA, media, and
  screen effects belong to the `Perform` implementation.
- If the workspace splits, path-based edges and `corvnox-` package names remain.
