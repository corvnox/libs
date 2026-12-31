// SPDX-License-Identifier: GPL-3.0-or-later

//! Table ordering, overlap and coverage checks.

use super::{WIDE_RANGES, ZERO_WIDTH_RANGES};

fn assert_sorted_non_overlapping(table: &[(u32, u32)]) {
    let mut previous_end = None;
    for &(start, end) in table {
        assert!(start <= end, "range {start:#X}..{end:#X} is inverted");
        if let Some(previous) = previous_end {
            assert!(previous < start, "range {start:#X} overlaps or is unsorted");
        }
        previous_end = Some(end);
    }
}

#[test]
fn tables_are_sorted_and_disjoint() {
    assert_sorted_non_overlapping(ZERO_WIDTH_RANGES);
    assert_sorted_non_overlapping(WIDE_RANGES);
}

#[test]
fn zero_width_table_covers_keycap_tags_and_format_controls() {
    for cp in [
        0x180E, 0x200D, 0x20E3, 0xFE0E, 0xFE0F, 0xE0067, 0xE007F, 0xE0100,
    ] {
        assert!(ZERO_WIDTH_RANGES.iter().any(|&(s, e)| s <= cp && cp <= e));
    }
}

#[test]
fn wide_table_keeps_emoji_modifiers_wide() {
    for cp in [0x1F3FB, 0x1F3FF] {
        assert!(WIDE_RANGES.iter().any(|&(s, e)| s <= cp && cp <= e));
        assert!(!ZERO_WIDTH_RANGES.iter().any(|&(s, e)| s <= cp && cp <= e));
    }
}
