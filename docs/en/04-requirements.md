# Requirements

## Functional

- `corvnox-types`: shared, allocation-free primitives for geometry, color,
  attributes, input modifiers, and protocol errors.
- `corvnox-text`: incremental chunk-independent UTF-8 decoding, scalar width
  classification from pinned tables (including `is_emoji_modifier`), and bounded
  cluster assembly/interning with emoji-modifier, keycap, tag, VS, and ZWJ rules.
- `corvnox-vt`: bounded chunk-independent streaming VT parser emitting
  `Perform` callbacks for print, execute, CSI, ESC, OSC, DCS, and APC, with
  UTF-8 recovery through `corvnox-text`.
- Build with only the pinned Rust toolchain and no third-party dependencies.
- Keep each library independently documentable and detachable under its
  `corvnox-*` package name.

## Non-functional

- Deterministic: no clocks, randomness, environment, filesystem, network, or
  hidden global state; VT parser output must not depend on input chunking.
- Bounded memory: `ParserLimits` caps parser parameters, intermediates, and
  OSC/DCS/APC payloads; clusters are capped at 64 UTF-8 bytes (`cluster.rs`);
  width tables are static and sorted.
- `no_std`: `corvnox-types` has no allocator; `corvnox-text` and `corvnox-vt`
  use only `alloc`.
- Bilingual English/Spanish docs per workspace and crate, each at most 100
  lines, with valid relative links.

## Security

- `#![forbid(unsafe_code)]` in every crate, plus the workspace `unsafe_code`
  deny lint.
- Library code does not panic or `unwrap` on untrusted input; overflow and
  invalid input become typed values or ignored/discarded states. Tests may use
  assertions and test-only helpers.
- Parsing is bounded. Over-limit CSI/DCS headers are ignored until their final
  byte, OSC overflow is discarded, and DCS/APC overflow aborts without a clean
  end. `Parser::reset` emits `dcs_abort`/`apc_abort` for open payloads.
- No side effects: the parser emits callbacks only. Clipboard, links,
  notifications, media, and DECRQCRA policy belong to the consumer.
- Code is GPL-3.0-or-later with SPDX headers on source and test files; docs are
  CC BY-SA 4.0.

## Compatibility

- Edition 2024; toolchain pinned to `1.100.0`; declared MSRV `1.100`.
- The kernel pins a git rev of this repository; the meta/integration step must
  bump it after this repo change (the kernel is not edited here).
- `no_std`: `corvnox-types` needs no allocator; `corvnox-text` and `corvnox-vt`
  require `alloc`.
- Only internal path dependencies exist.

## Intentionally not implemented yet

- No screen model, modes, scrollback, reflow, damage tracking, renderer, or
  terminal policy in `corvnox-vt`.
- No DECRQCRA handling or default-off gate in `corvnox-vt`; it is an ordinary CSI
  final byte and the consumer enforces policy.
- No full UAX #29 segmentation, normalization, bidi handling, or widths beyond
  0/1/2 in `corvnox-text`; cluster joins are conservative and modifier bases use
  a documented block rule rather than exact Unicode property tables.
- No serialization, validation helpers, or color resolution in `corvnox-types`.
- No cargo-fuzz targets in `fuzz/`; `vt/tests/fuzz.rs` holds a deterministic
  pseudo-random chunking test.

## Testing and next steps

- Tests: `types/tests/primitives.rs` (constructors, flags, errors, size
  budgets); `text/tests/{utf8,width,cluster,sequences,deterministic}.rs` (UTF-8
  splits, invalid input, widths, emoji modifiers/keycaps/tags/VS, clusters,
  interning, 64-byte cap, deterministic split/cluster properties);
  `vt/tests/*.rs` (CSI, ESC, OSC, DCS, APC, UTF-8, byte-wise/random chunk
  invariance); `tables/width.rs` (sorted/disjoint and coverage tables).
- Next: cargo-fuzz targets for parser and text APIs, wider Unicode
  width/cluster coverage with tracked snapshots, golden stream fixtures, and
  `cargo-deny`/audit jobs in CI.
