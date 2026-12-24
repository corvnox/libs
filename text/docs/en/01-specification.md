# corvnox-text specification

## Responsibilities

Incremental UTF-8 decoding across arbitrary chunks, scalar cell-width
classification, and conservative cluster assembly/interning. `#![no_std]` with
`alloc`, `#![forbid(unsafe_code)]`; depends only on `corvnox-types`.

## Module layout (RFMT)

`text/src/lib.rs` only wires modules (`extern crate alloc;`, module declarations,
explicit re-exports).

| Path | Responsibility | Public items |
|---|---|---|
| `utf8.rs` | Byte-at-a-time UTF-8 decoding | `Utf8Decoder`, `Utf8Step` |
| `width.rs` | Scalar width classification | `char_width`, `is_zero_width`, `is_regional_indicator` |
| `cluster.rs` | Cluster assembly and interning | `Cluster`, `ClusterTable` |
| `tables/width.rs` | Static sorted width ranges | private; internal test only |

`tables/mod.rs` is wiring only; `tables/width.rs` holds pinned, sorted,
non-overlapping `ZERO_WIDTH_RANGES` and `WIDE_RANGES`.

## Public API

- **`Utf8Step`** (`utf8.rs:11-18`): `Pending` (partial multibyte buffered),
  `Char(char)` (complete scalar), `Invalid` (bad input; decoder reset).
- **`Utf8Decoder`** (`utf8.rs:22-100`): `new()` / `Default` (empty),
  `is_pending()`, `reset()`, `feed(byte) -> Utf8Step`. ASCII bytes below `0x80`
  complete immediately. Accepted leads: `0xC2..=0xDF` (2 bytes), `0xE0..=0xEF`
  (3), `0xF0..=0xF4` (4); others are invalid. Continuation bytes must match
  `byte & 0xC0 == 0x80`. Completed sequences are validated with
  `core::str::from_utf8`, rejecting overlong forms, surrogates, and out-of-range
  values. The decoder resets after every completed or invalid sequence; an
  invalid byte is consumed and yields `Invalid` with no buffered state.
- **`char_width(c) -> u8`** (`width.rs:14-20`): returns `0`, `1`, or `2`.
  Zero width wins (`is_zero_width`), then `WIDE_RANGES` gives `2`, else `1`.
  `is_zero_width(c)` is true for controls (`char::is_control`) or zero-width
  ranges (combining marks, format characters, variation selectors, ZWJ, bidi
  controls). `is_regional_indicator` matches `U+1F1E6..=U+1F1FF`. Lookup uses
  binary search over static tables.
- **`Cluster`** (`cluster.rs:29-104`): `new(ch)` stores one scalar; a standalone
  zero-width scalar gets width `1`, otherwise `char_width(ch)`. Accessors
  `text() -> &str`, `width() -> u8`; `try_push(ch) -> bool` extends the cluster
  or returns `false` leaving it unchanged.
- **`ClusterTable`** (`cluster.rs:108-159`): `new()` / `Default`; `try_intern`
  and `intern` deduplicate by cluster text and assign sequential `u32` ids from
  `0`; `get(id) -> Option<&Cluster>`, `len()`, `is_empty()`. `try_intern`
  returns `ProtocolError` with `ErrorCode::LimitExceeded` if the `u32` id space
  is exhausted; `intern` returns `u32::MAX` and never panics.

## Cluster join policy and bounds

`try_push` is conservative, not full UAX #29:

- Zero-width scalars always extend the cluster; `U+FE0F` (VS16) raises width `1`
  to `2`.
- Any scalar after a trailing ZWJ (`U+200D`) extends the cluster and raises
  width to at least `2` when that scalar is wide.
- Exactly two regional indicators form one width-2 cluster; a third is rejected.
- Anything else is rejected without modifying the cluster.
- `MAX_CLUSTER_BYTES = 64` (`cluster.rs:25`) caps one cluster's UTF-8 length; a
  push that would exceed 64 bytes is rejected before mutation.

## Invariants, non-goals, boundaries

- Width tables are sorted by start and non-overlapping, enforced by
  `tables/width.rs::tests::tables_are_sorted_and_disjoint`.
- No panics, `unwrap`, or `unsafe` in library code; clusters and tables are
  bounded.
- Non-goals: full grapheme segmentation, normalization, bidi, locale-dependent
  widths, widths above 2, width-table generation scripts, and terminal policy.
  `corvnox-text` must not depend on `corvnox-vt`, kernel, renderer, or OS code.
