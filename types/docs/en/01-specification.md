# corvnox-types specification

## Responsibilities

Plain data and pure helpers only: no I/O, OS, policy, rendering, parsing, clocks,
allocation, or external dependencies (`types/src/lib.rs`). The crate is
`#![no_std]` and `#![forbid(unsafe_code)]`.

## Module layout (RFMT)

`types/src/lib.rs` declares five modules and re-exports the curated API. Each
module is one cohesive responsibility under ~100 lines:

| File | Responsibility | Public items |
|---|---|---|
| `attrs.rs` | Cell attributes | `AttrFlags`, `UnderlineStyle`, `Attrs` |
| `color.rs` | Color specifications | `Rgb8`, `ColorSpec` |
| `error.rs` | Protocol error values | `ErrorCode`, `ProtocolError`, `Result<T>` |
| `geometry.rs` | Grid/pixel geometry | `CellPos`, `CellSize`, `PixelRect` |
| `input.rs` | Input modifier flags | `Modifiers` |

## Public API

- **`AttrFlags(u16)`** (`attrs.rs:8-64`): flags `BOLD`, `DIM`, `ITALIC`,
  `BLINK`, `REVERSE`, `HIDDEN`, `STRIKETHROUGH`, `OVERLINE` (bits 0..7, mask
  `0x00FF`). Methods: `empty`, `insert`, `remove`, `contains` (all flags in
  `other`), `bits`, `from_bits_truncate`. `Default` is empty.
- **`UnderlineStyle`** (`attrs.rs:67-82`): `None` (default), `Single`, `Double`,
  `Curly`, `Dotted`, `Dashed`.
- **`Attrs`** (`attrs.rs:85-97`): `fg`, `bg`, `flags`, `underline`,
  `underline_color: Option<ColorSpec>`; defaults are default colors, empty
  flags, `UnderlineStyle::None`, `None` underline color.
- **`Rgb8`** (`color.rs:6-22`): `r`, `g`, `b`; `Rgb8::new(r, g, b)`; default
  black `(0, 0, 0)`.
- **`ColorSpec`** (`color.rs:25-34`): `Default` (default), `Indexed(u8)`,
  `Rgb(Rgb8)`.
- **`ErrorCode`** (`error.rs:8-30`): `InvalidSequence`, `PayloadTooLarge`,
  `LimitExceeded`, `Unsupported`; `Display` gives lowercase text (`"invalid
  sequence"`, `"payload too large"`, `"limit exceeded"`, `"unsupported"`).
- **`ProtocolError`** (`error.rs:33-55`): `code: ErrorCode`, `detail: &'static
  str`; `ProtocolError::new(code, detail)`. `Display` is `"{code}: {detail}"`;
  implements `core::error::Error`.
- **`Result<T>`** (`error.rs:58`): `core::result::Result<T, ProtocolError>`.
- **`CellPos`** (`geometry.rs:6-20`): `row`, `col`; `CellPos::new(row, col)`;
  default `(0, 0)`.
- **`CellSize`** (`geometry.rs:23-37`): `rows`, `cols`; `CellSize::new(rows,
  cols)`; default `(0, 0)`.
- **`PixelRect`** (`geometry.rs:40-63`): `x`, `y`, `width`, `height` (`u32`);
  `PixelRect::new(...)`; default all zero.
- **`Modifiers(u8)`** (`input.rs:6-62`): flags `SHIFT`, `ALT`, `CTRL`, `SUPER`,
  `HYPER`, `META`, `CAPS_LOCK`, `NUM_LOCK` (bits 0..7, mask `0xFF`); same
  bit-flag methods as `AttrFlags`. `Default` is empty.

All public types derive `Clone, Copy, Debug, Default, PartialEq, Eq, Hash`.

## Invariants

- `from_bits_truncate` discards undefined bits: `AttrFlags` masks to `0x00FF`,
  `Modifiers` to `0xFF`.
- Constructors and `empty()` are `const`; no method allocates or panics.
- Size budgets asserted in `types/tests/primitives.rs:120-133`:
  `CellPos`/`CellSize` = two `usize`; `PixelRect` = 16; `Rgb8` = 3; `Modifiers`
  = 1; `AttrFlags` = 2; `UnderlineStyle` = 1; `ErrorCode` = 1; `ColorSpec` <= 8;
  `Attrs` <= 24; `ProtocolError` <= 32.

## Non-goals and boundaries

No SGR/escape parsing or formatting, color resolution or palette lookup, grid
coordinate validation, serialization, conversion traits, or terminal policy.
The crate is a pure data vocabulary shared upward; it must not depend on
`corvnox-text`, `corvnox-vt`, kernel, renderer, or OS code.
