// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell width classification from pinned static Unicode range tables.

use crate::tables::width::{WIDE_RANGES, ZERO_WIDTH_RANGES};

/// Returns the cell width of a single scalar value: `0`, `1`, or `2`.
///
/// Controls, combining marks, format characters, variation selectors, and the
/// zero-width joiner have width `0`. East Asian wide/fullwidth ranges,
/// Hangul, CJK, and common emoji blocks have width `2`. Everything else has
/// width `1`.
#[must_use]
pub fn char_width(c: char) -> u8 {
    let cp = c as u32;
    if is_zero_width(c) {
        return 0;
    }
    if in_ranges(WIDE_RANGES, cp) { 2 } else { 1 }
}

/// Returns `true` when the scalar value occupies no cell of its own.
#[must_use]
pub fn is_zero_width(c: char) -> bool {
    c.is_control() || in_ranges(ZERO_WIDTH_RANGES, c as u32)
}

/// Returns `true` for emoji skin-tone modifiers U+1F3FB..=U+1F3FF.
#[must_use]
pub fn is_emoji_modifier(c: char) -> bool {
    matches!(c as u32, 0x1F3FB..=0x1F3FF)
}

/// Returns `true` for regional indicator symbols U+1F1E6..=U+1F1FF.
#[must_use]
pub fn is_regional_indicator(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

fn in_ranges(table: &[(u32, u32)], cp: u32) -> bool {
    let mut low = 0;
    let mut high = table.len();
    while low < high {
        let mid = low + (high - low) / 2;
        let Some(&(start, end)) = table.get(mid) else {
            return false;
        };
        if cp < start {
            high = mid;
        } else if cp > end {
            low = mid + 1;
        } else {
            return true;
        }
    }
    false
}
