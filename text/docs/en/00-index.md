# corvnox-text — index

`corvnox-text` (`text/`) holds text policy primitives for Corvnox Terminal:
incremental byte-at-a-time UTF-8 decoding, cell width classification from pinned
range tables, and grapheme-like cluster assembly with stable interning.

The crate is `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, and no
third-party dependencies (`text/src/lib.rs:1-21`). It depends on `corvnox-types`
only for `ErrorCode` and `ProtocolError` used by cluster interning. It has no
I/O, clocks, locale data, normalization, or full UAX #29 segmentation.

## Documentation map

- [01-specification.md](01-specification.md) — modules, public API, cluster join
  policy, width tables, invariants, non-goals, boundaries.
- [02-build.md](02-build.md) — package facts, commands, tests, license headers.
- [03-usage.md](03-usage.md) — decoder, width, cluster, bounded cluster, and
  `ClusterTable` examples.
- [04-requirements.md](04-requirements.md) — requirements, security,
  compatibility, gaps, next steps.

Spanish: [../es/00-index.md](../es/00-index.md). Workspace index:
[../../../docs/en/00-index.md](../../../docs/en/00-index.md).

## Dependencies and consumers

Dependencies: `corvnox-types` (path dependency, error values only); no external
crates. [`corvnox-vt`](../../../vt/docs/en/00-index.md) uses `Utf8Decoder` and
`Utf8Step` for ground-state UTF-8 recovery. Future screen, scrollback, selection,
and renderer layers can use the width and cluster APIs.

## Current status

Version `0.1.0`, edition 2024, MSRV 1.100, license `GPL-3.0-or-later`. Integration
tests in `text/tests/{utf8,width,cluster,sequences,deterministic}.rs` cover UTF-8
split boundaries and invalid inputs, width classification including emoji
modifiers/keycaps/tags/VS, cluster joins (combining, ZWJ, VS16/VS15, regional
indicators, emoji modifiers, byte cap), interning, deterministic split
invariance, and bounded cluster invariants. Unit tests in
`text/src/tables/width.rs` check sorted/disjoint and coverage invariants. The
crate is pre-1.0.

## License

Code: GPL-3.0-or-later. Documentation: CC BY-SA 4.0.
