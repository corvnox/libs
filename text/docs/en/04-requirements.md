# corvnox-text — requirements

## Functional

- Decode UTF-8 incrementally one byte per `feed` call, preserving partial
  multibyte state across chunks; emit `Pending`, `Char(char)`, or `Invalid`; reset
  buffered state after completion, invalid input, or `reset()`.
- Classify scalar cell width as `0`, `1`, or `2` from pinned static tables
  (`char_width`), expose `is_zero_width`, `is_emoji_modifier` (U+1F3FB..=1F3FF),
  and `is_regional_indicator`, and keep tables sorted and disjoint.
- Assemble clusters conservatively (`Cluster::new`, `try_push`) with combining,
  ZWJ, VS15/VS16, emoji skin-tone modifier, keycap, tag, and regional-indicator
  pair rules; reject other scalars without mutating; cap UTF-8 length at 64 bytes.
  Modifiers extend emoji-capable block bases (or one trailing VS16), keep width 2,
  and reject repeated modifiers and ASCII/Latin/control/CJK bases.
- Intern clusters by text with stable sequential `u32` ids (`ClusterTable`);
  `try_intern` returns `ErrorCode::LimitExceeded` when ids run out.

## Non-functional

- `#![no_std]` with `alloc`; no third-party dependencies; only `corvnox-types`
  for shared error values.
- Deterministic and pure: no I/O, clocks, locale, environment, filesystem,
  network, or global state; results depend only on inputs and static tables.
  Property-style tests use fixed pseudo-random seeds.
- Bounded work: fixed 4-byte UTF-8 buffer, binary-search width lookup, 64-byte
  cluster cap, `BTreeMap`-backed intern index; deterministic tests are bounded.
- Bilingual English/Spanish docs, at most 100 lines per file, valid relative
  links.

## Security

- `#![forbid(unsafe_code)]` in `text/src/lib.rs`, plus the workspace lint.
- No panics or `unwrap` on untrusted input; `feed` uses checked slice access and
  `core::str::from_utf8`; `Cluster::try_push` checks length before mutation;
  `ClusterTable::intern` uses `unwrap_or(u32::MAX)`.
- Bounded DoS surface: fixed UTF-8 buffer, 64-byte cluster cap rejecting
  combining/ZWJ/modifier floods, and a bounded id space reported as a typed error
  by `try_intern`.
- No side effects: text primitives never touch clipboard, links, or screen state.
- Code GPL-3.0-or-later with SPDX headers; docs CC BY-SA 4.0.

## Compatibility

- Edition 2024, toolchain 1.100.0 pinned in the workspace, MSRV `1.100`.
- `no_std` + `alloc`; runs on targets with a global allocator.
- Pre-1.0 API (`0.1.0`); breaking changes must coordinate with `corvnox-vt`
  (UTF-8 decoder) and future consumers; `is_emoji_modifier` is additive.
- The kernel pins a git revision of this repository; the meta/integration step
  must bump it after this repo change (the kernel is not edited here).

## Intentionally not implemented yet

- No full UAX #29 segmentation, normalization, or bidi; join rules are
  conservative, and modifier-base detection is a block rule rather than exact
  Unicode property tables. Keycaps without VS16 stay width 1.
- No locale-sensitive width, widths beyond 0/1/2, public range-table inspection,
  or version metadata.
- No mode that preserves or returns the invalid interrupting byte from
  `Utf8Decoder::feed`; callers handle ASCII/controls before feeding.
- No cluster table eviction/removal API; `ClusterTable` grows monotonically.
- No fuzzing harness in `fuzz/`.

## Testing and next steps

- `text/tests/{utf8,width,cluster,sequences,deterministic}.rs` cover every UTF-8
  split boundary, invalid leads/continuations/overlong/surrogate/out-of-range
  sequences, recovery, width classes, keycaps/tags/VS, emoji modifiers, ZWJ
  families, regional-indicator pairs, interning, 64-byte cap rejections, and
  deterministic decoder split/cluster bound properties. `tables/width.rs` tests
  sorted/disjoint and coverage invariants.
- Next: broader generated-scalar properties, cargo-fuzz targets for
  `Utf8Decoder` and `Cluster::try_push`, golden width/cluster fixtures with a
  documented Unicode snapshot, and id-exhaustion tests.
