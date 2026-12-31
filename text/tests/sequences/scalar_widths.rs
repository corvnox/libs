// SPDX-License-Identifier: GPL-3.0-or-later

//! Width helper agreement for sequence scalars.

use corvnox_text::{char_width, is_zero_width};

#[test]
fn width_table_helpers_agree_on_sequence_scalars() {
    for ch in [
        '\n',
        '\u{0301}',
        '\u{FE0E}',
        '\u{FE0F}',
        '\u{200D}',
        '\u{20E3}',
        '\u{E0067}',
    ] {
        assert_eq!(char_width(ch), 0);
        assert!(is_zero_width(ch));
    }
    for ch in ['👍', '🏽', '\u{1F1E6}', '\u{1F3F4}', '💻'] {
        assert_eq!(char_width(ch), 2);
        assert!(!is_zero_width(ch));
    }
}
