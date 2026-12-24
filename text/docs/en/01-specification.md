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
| `width.rs` | Scalar width/class predicates | `char_width`, `is_zero_width`, `is_emoji_modifier`, `is_regional_indicator` |
| `cluster.rs` | Cluster assembly and interning | `Cluster`, `ClusterTable` |
| `tables/width.rs` | Static sorted width ranges | private; internal tests only |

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
  controls, keycap U+20E3, tags U+E0000..=E007F). `is_emoji_modifier` matches
  skin-tone modifiers `U+1F3FB..=U+1F3FF` (kept as width-2 scalars);
  `is_regional_indicator` matches `U+1F1E6..=U+1F1FF`. Lookup is binary search.
- **`Cluster`** (`cluster.rs:31-132`): `new(ch)` stores one scalar; a standalone
  zero-width scalar gets width `1`, otherwise `char_width(ch)`. Accessors
  `text() -> &str`, `width() -> u8`; `try_push(ch) -> bool` extends the cluster
  or returns `false` leaving it unchanged.
- **`ClusterTable`** (`cluster.rs:138-189`): `new()` / `Default`; `try_intern`
  and `intern` deduplicate by cluster text and assign sequential `u32` ids from
  `0`; `get(id) -> Option<&Cluster>`, `len()`, `is_empty()`. `try_intern`
  returns `ProtocolError` with `ErrorCode::LimitExceeded` if the `u32` id space
  is exhausted; `intern` returns `u32::MAX` and never panics.

## Cluster join policy and bounds

`try_push` is conservative, not full UAX #29:

- Zero-width scalars always extend the cluster: combining marks, formats, tags,
  keycap U+20E3, VS15, and VS16. VS16 raises width `1` to `2` and never lowers
  width `2`; VS15 leaves width unchanged.
- Any scalar after a trailing ZWJ (`U+200D`) extends the cluster and raises
  width to at least `2` when that scalar is wide (families, professions, and a
  modifier after ZWJ).
- Emoji skin-tone modifiers extend an emoji-capable base: the last scalar
  (skipping one trailing VS16) must lie in `U+1F000..=U+1FAFF` or
  `U+2600..=U+27BF`, and must not itself be a modifier or regional indicator.
  Width becomes `2`; a directly repeated modifier is rejected, as are ASCII,
  Latin, control, and CJK bases (`a🏽` is rejected).
- Keycaps join `base + VS16 + U+20E3` at width `2`; bare `base + U+20E3` stays
  width `1`. Tag flags join zero-width tag scalars and keep width `2`. Exactly
  two regional indicators form one width-2 cluster; a third is rejected.
- Anything else is rejected without modifying the cluster.
- `MAX_CLUSTER_BYTES = 64` (`cluster.rs:27`) caps one cluster's UTF-8 length; a
  push that would exceed 64 bytes is rejected before mutation.

## Invariants, non-goals, boundaries

- Width tables are sorted by start and non-overlapping, enforced by
  `tables/width.rs::tests::tables_are_sorted_and_disjoint`, plus coverage tests
  for keycap/tag/format zero-width scalars and wide modifiers.
- No panics, `unwrap`, or `unsafe` in library code; clusters and tables are
  bounded. Deterministic integration tests check decoder split invariance and
  bounded cluster pushes/rejections without third-party crates.
- Non-goals: full UAX #29 segmentation, normalization, bidi, locale-dependent
  widths, widths above 2, width-table generation scripts, and terminal policy.
  Emoji-modifier base detection is a conservative block rule, not Unicode
  property tables. `corvnox-text` must not depend on `corvnox-vt`, kernel,
  renderer, or OS code. The kernel pins a git rev of this repo; the
  meta/integration step must bump it after this repo change.
