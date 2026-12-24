# corvnox-text — requirements

## Functional

- Decode UTF-8 incrementally one byte per `feed` call, preserving partial
  multibyte state across chunks; emit `Pending`, `Char(char)`, or `Invalid`; reset
  buffered state after completion, invalid input, or `reset()`.
- Classify scalar cell width as `0`, `1`, or `2` from pinned static tables
  (`char_width`), expose `is_zero_width` and `is_regional_indicator`, and keep
  tables sorted and disjoint.
- Assemble clusters conservatively (`Cluster::new`, `try_push`) with combining,
  ZWJ, VS16, and regional-indicator pair rules; reject other scalars without
  mutating; cap cluster UTF-8 length at 64 bytes.
- Intern clusters by text with stable sequential `u32` ids (`ClusterTable`);
  `try_intern` returns `ErrorCode::LimitExceeded` when ids run out.

## Non-functional

- `#![no_std]` with `alloc`; no third-party dependencies; only `corvnox-types`
  for shared error values.
- Deterministic and pure: no I/O, clocks, locale, environment, filesystem,
  network, or global state; results depend only on inputs and static tables.
- Bounded work: fixed 4-byte UTF-8 buffer, binary-search width lookup, 64-byte
  cluster cap, `BTreeMap`-backed intern index.
- Bilingual English/Spanish docs, at most 100 lines per file, valid relative
  links.

## Security

- `#![forbid(unsafe_code)]` in `text/src/lib.rs`, plus the workspace lint.
- No panics or `unwrap` on untrusted input; `feed` uses checked slice access and
  `core::str::from_utf8`; `Cluster::try_push` checks length before mutation;
  `ClusterTable::intern` uses `unwrap_or(u32::MAX)`.
- Bounded DoS surface: fixed UTF-8 buffer, 64-byte cluster cap rejecting
  combining/ZWJ floods, and a bounded id space reported as a typed error by
  `try_intern`.
- No side effects: text primitives never touch clipboard, links, or screen state.
- Code GPL-3.0-or-later with SPDX headers; docs CC BY-SA 4.0.

## Compatibility

- Edition 2024, toolchain 1.100.0 pinned in the workspace, MSRV `1.100`.
- `no_std` + `alloc`; runs on targets with a global allocator.
- Pre-1.0 API (`0.1.0`); breaking changes must coordinate with `corvnox-vt`
  (UTF-8 decoder) and future consumers.

## Intentionally not implemented yet

- No full UAX #29 segmentation, normalization, or bidi; join rules are
  conservative.
- No locale-sensitive width, widths beyond 0/1/2, public range-table inspection,
  or version metadata.
- No mode that preserves or returns the invalid interrupting byte from
  `Utf8Decoder::feed`; callers handle ASCII/controls before feeding.
- No cluster table eviction/removal API; `ClusterTable` grows monotonically.
- No fuzzing harness in `fuzz/`.

## Testing and next steps

- `text/tests/text.rs` covers every UTF-8 split boundary, invalid
  leads/continuations/overlong/surrogate/out-of-range sequences, recovery, width
  classes, cluster joins and rejections, regional-indicator pairs, interning
  deduplication, and the 64-byte cap; `tables/width.rs` tests sorted/disjoint
  tables.
- Next: property tests for decoder chunk invariance and cluster bounds,
  cargo-fuzz targets for `Utf8Decoder` and `Cluster::try_push`, golden
  width/cluster fixtures with a documented Unicode snapshot, and id-exhaustion
  tests.
