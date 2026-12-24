# corvnox-vt specification

## Responsibilities

A bounded, chunk-independent VT500-style parser state machine. It buffers
sequence state and invokes `Perform` callbacks; it holds no screen state, does no
I/O, forbids `unsafe`, uses `alloc`, and depends only on `corvnox-text`
(`Utf8Decoder`, `Utf8Step`).

## Module layout (RFMT)

`vt/src/lib.rs` only wires modules and re-exports `ParserLimits`, `Param`,
`Params`, `Parser`, and `Perform`.

| Path | Responsibility |
|---|---|
| `limits.rs` | `ParserLimits` bounds and defaults |
| `params.rs` | Public `Param`/`Params`, crate-private `ParamsBuilder` |
| `perform.rs` | `Perform` trait and default no-op payload hooks |
| `parser/mod.rs` | Wiring only; re-exports `Parser` |
| `parser/parser.rs` | `Parser` state, `new`, `Default`, `reset`, `advance` |
| `parser/state.rs` | Private `State` enum (20 VT500-style states) |
| `parser/control.rs` | Ground text/UTF-8 dispatch and ESC transitions |
| `parser/csi.rs` | CSI entry/params/intermediates/ignore and dispatch |
| `parser/strings/mod.rs` | Wiring for control-string parsers |
| `parser/strings/osc.rs` | OSC buffering, termination, number/payload parse |
| `parser/strings/dcs.rs` | DCS header parsing and hook |
| `parser/strings/dcs_payload.rs` | DCS payload streaming, abort, ignore drain |
| `parser/strings/apc.rs` | APC payload streaming, end/abort |
| `parser/strings/sospm.rs` | SOS/PM draining until ST or abort |

## Public API

- **`ParserLimits`** (`limits.rs:7-36`): `Clone, Copy, Debug, PartialEq, Eq`,
  `Default`. Defaults: `max_params` 32, `max_subparams` 8, `max_param_value`
  65535, `max_intermediates` 4, `max_osc_bytes` 65536, `max_dcs_bytes` 4 MiB
  (`4 * 1024 * 1024`), `max_apc_bytes` 65536.
- **`Param`** (`params.rs:11-14`): public `values: Vec<u32>`, primary value at
  index zero followed by subparameters.
- **`Params`** (`params.rs:18-54`): bounded parameter list; `len`, `is_empty`,
  `get(index) -> Option<&[u32]>`, `value(index, default) -> u32`, and `iter()`
  over value slices. Derives `Clone, Debug, Default, PartialEq, Eq`.
- **`Perform`** (`perform.rs:6-46`): required `print(char)`, `execute(u8)`,
  `csi_dispatch(&Params, &[u8], Option<u8>, u8)`, `esc_dispatch(&[u8], u8)`,
  `osc_dispatch(u32, &[u8])`; default no-op `dcs_hook(&Params, &[u8], Option<u8>,
  u8)`, `dcs_put(u8)`, `dcs_unhook()`, `dcs_abort()`, `apc_start()`, `apc_put(u8)`,
  `apc_end()`, `apc_abort()`.
- **`Parser`** (`parser/parser.rs:16-118`): `new(limits)`, `Default` (default
  limits), `reset(&mut impl Perform)`, `advance(&mut impl Perform, &[u8])`.

## Behavior and limits

- **Ground**: ASCII below `0x80` completes immediately: `ESC` starts escape,
  `0x00..=0x1F` calls `execute`, `0x7F` is ignored, other ASCII prints. A pending
  UTF-8 sequence is discarded and emits `print('\u{FFFD}')` first. Bytes `>= 0x80`
  go through `Utf8Decoder`; `Char` prints, `Invalid` prints `U+FFFD`.
- **ESC**: `[`, `]`, `P`, `_`, `X`/`^` start CSI, OSC, DCS, APC, and SOS/PM.
  `ESC \` (ST) returns to ground silently. Other final bytes call `esc_dispatch`.
  `CAN` (`0x18`) and `SUB` (`0x1A`) execute and abort to ground; C0 controls
  execute inline; DEL is ignored; ESC restarts; intermediates are capped
  (`max_intermediates`, extras dropped).
- **CSI**: private markers `< = > ?`; `;` separates parameters and `:` starts
  subparameters; empty parameters default to `0`; digits saturate and clamp at
  `max_param_value`. Exceeding `max_params` or `max_subparams`, or malformed
  bytes, move to ignore until the final byte with no dispatch. Final dispatch
  passes params, intermediates, private marker, and final byte. `CAN`/`SUB`
  abort with `execute`, ESC restarts, C0 controls execute inline, DEL and
  non-ASCII are ignored. SGR-like `38:2::1:2:3` arrives as `[38, 2, 0, 1, 2, 3]`.
- **OSC**: terminated by BEL (`0x07`) or ST (`ESC \`). Requires at least one
  digit; with a following `;`, later bytes are payload, otherwise payload is
  empty (e.g. OSC 110). The number saturates at `u32::MAX`; payload bytes pass
  verbatim. Overflow beyond `max_osc_bytes` discards the whole OSC until a
  terminator and suppresses `osc_dispatch`. `CAN`/`SUB` abort to ground; an ESC
  not followed by `\` aborts and is reprocessed as an escape sequence.
- **DCS**: header parses like CSI; malformed or over-limit headers are ignored
  until ST. A valid header calls `dcs_hook` and streams payload via `dcs_put`; a
  clean ST calls `dcs_unhook`. Exceeding `max_dcs_bytes` emits `dcs_abort` on the
  first over-limit byte, stops puts, and drains until ST without `dcs_unhook`.
  `CAN`/`SUB` execute then `dcs_abort`; other ESC aborts and reprocesses.
- **APC**: `ESC _` calls `apc_start` immediately; payload bytes call `apc_put`.
  Overflow beyond `max_apc_bytes` emits `apc_abort` once, stops puts, and a later
  clean ST does not call `apc_end`. `CAN`/`SUB` execute then abort; other ESC
  aborts and reprocesses.
- **SOS/PM**: `ESC X` and `ESC ^` are drained until ST (silent) or abort.
- **Reset**: `reset(sink)` emits `dcs_abort` or `apc_abort` if a DCS or APC
  payload is open, clears state/params/intermediates/private/OSC buffers and
  counters, resets the UTF-8 decoder, and keeps limits.

## Invariants, non-goals, boundaries

- Output is independent of chunking; parsing is bounded by `ParserLimits`; no
  panics, `unwrap`, or `unsafe` in library code.
- DECRQCRA (`CSI ... y`) is not special-cased: it dispatches as ordinary CSI and
  the consumer applies policy (security default is off).
- Non-goals: screen/grid model, modes, scrollback, reflow, renderer, shaping,
  sixel/kitty graphics, OSC/DCS validation, clipboard/link policy, or OS/kernel
  integration; `corvnox-vt` must not depend on kernel, renderer, or OS code.
