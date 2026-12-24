# corvnox-vt — index

`corvnox-vt` (`vt/`) is a bounded, chunk-independent streaming VT parser. It
turns terminal byte streams into semantic callbacks through `Perform` and holds
no screen state.

The crate is `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, and depends
only on `corvnox-text` for incremental UTF-8 decoding (`vt/src/lib.rs:1-23`). It
does no I/O, owns no grid, modes, scrollback, or rendering, and has no
third-party dependencies. Protocol policy (clipboard, links, media, DECRQCRA,
screen effects) belongs to the `Perform` implementation.

## Documentation map

- [01-specification.md](01-specification.md) — modules, public API, state
  machine behavior, limits, abort/reset semantics, invariants, non-goals.
- [02-build.md](02-build.md) — package facts, commands, tests, license.
- [03-usage.md](03-usage.md) — `ParserLimits`, `Params`, `Perform`, a
  `RecordingSink`, limits and `reset` examples.
- [04-requirements.md](04-requirements.md) — requirements, security,
  compatibility, gaps, next steps.

Spanish: [../es/00-index.md](../es/00-index.md). Workspace index:
[../../../docs/en/00-index.md](../../../docs/en/00-index.md).

## Dependencies and consumers

Dependencies: `corvnox-text` (path dependency; transitively `corvnox-types`); no
third-party crates. Consumers: future kernel/parser host, screen model, and
input/terminal layers implementing `Perform`. None are wired here yet.

## Current status

Version `0.1.0`, edition 2024, MSRV 1.100, license `GPL-3.0-or-later`.
Integration tests cover CSI, ESC, OSC, DCS, APC, UTF-8 recovery, reset, and
chunking invariance (including a deterministic pseudo-random test in
`vt/tests/fuzz.rs`). The crate is pre-1.0 with a small callback-only API.

## License

Code: GPL-3.0-or-later. Documentation: CC BY-SA 4.0.
