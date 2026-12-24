# corvnox-vt — requirements

## Functional

- Parse terminal byte streams as a VT500-style state machine, independent of
  chunking, and emit `Perform` callbacks: `print`, `execute`, `csi_dispatch`,
  `esc_dispatch`, `osc_dispatch`, plus DCS and APC hooks.
- Decode ground-state UTF-8 incrementally via `corvnox-text::Utf8Decoder` and
  report invalid bytes as `U+FFFD`; handle C0 controls, DEL, ESC/CSI/OSC/DCS/APC/
  SOS/PM, ST termination, and CAN/SUB aborts.
- Parse bounded CSI/DCS parameters (primary plus colon subparameters, private
  markers `< = > ?`, intermediates) into `Params`/`Param`; clamp numeric values
  to `max_param_value`; ignore over-limit/malformed sequences until final byte.
- Enforce `ParserLimits` for parameters, subparameters, values, intermediates,
  and OSC/DCS/APC byte caps; expose exact abort/end behavior on overflow and
  `Parser::reset`.
- Provide `Parser::new`, `Parser::default`, `Parser::advance`,
  `Parser::reset(&mut impl Perform)`.

## Non-functional

- `#![no_std]` with `alloc`; no third-party dependencies; only `corvnox-text`
  (and transitively `corvnox-types`).
- Deterministic and side-effect free: no screen state, I/O, clock, environment,
  filesystem, network, or global state; output depends only on bytes, parser
  state, and limits.
- Bounded memory: params/intermediates and streaming buffers honor
  `ParserLimits`; DCS and APC payloads are not stored in the parser.
- Bilingual English/Spanish docs, at most 100 lines per file, valid relative
  links.

## Security

- `#![forbid(unsafe_code)]` in `vt/src/lib.rs`, plus the workspace lint.
- No panics or `unwrap` on untrusted input; checked slice access, saturating
  arithmetic, explicit limits, and ignore/discard/abort states.
- Bounded DoS surface: parameter/subparameter counts, numeric clamping,
  intermediate cap, OSC buffer cap with whole-sequence discard, DCS/APC byte caps
  with abort; `reset` aborts open payloads and clears buffers/decoder.
- No policy side effects: DECRQCRA, clipboard, links, notifications, and media
  are not implemented here; the consumer enforces secure defaults (DECRQCRA off
  per project security model).
- Code GPL-3.0-or-later with SPDX headers; docs CC BY-SA 4.0.

## Compatibility

- Edition 2024, toolchain 1.100.0 pinned in the workspace, MSRV `1.100`.
- `no_std` + `alloc`; usable on targets with a global allocator.
- Pre-1.0 API (`0.1.0`); breaking changes require coordinated updates for future
  parser-host consumers.

## Intentionally not implemented yet

- No screen/grid model, cursor, modes, scrollback, reflow, damage tracking,
  renderer, or input encoding; the parser emits callbacks only.
- No DECRQCRA implementation or default-off gate; policy is external.
- No semantic decoding of OSC/DCS/APC payloads or sixel/kitty graphics; payloads
  pass as raw bytes.
- No OSC 8/link sanitization, clipboard handling, or media quotas.
- No standalone cargo-fuzz targets in `fuzz/`.

## Benchmarks

`cargo bench -p corvnox-vt` baseline (optimized, local run): `parser` 165.31
MiB/s; `unicode` decode+width 69.52 MiB/s. Targets live in `vt/benches/`.

## Testing and next steps

- `tests/csi.rs`, `escape.rs`, `osc.rs`, `dcs.rs`, `apc.rs`, `utf8.rs` cover the
  state machine and limits; `tests/fuzz.rs` runs 3,000 pseudo-random streams
  under default and tight limits, asserting no panic and identical events for
  unchunked, byte-wise, and chunked delivery; `tests/common/mod.rs` provides
  `RecordingSink` and run helpers; `tests/dcs.rs` and `tests/apc.rs` cover
  `reset` aborts.
- `fuzz/fuzz_parser.rs` and `fuzz/fuzz_utf8.rs` cargo-fuzz targets compile;
  next: run them under libFuzzer, add property tests, golden hostile-stream
  fixtures, explicit limit-boundary tests, and known-deviation tracking.
