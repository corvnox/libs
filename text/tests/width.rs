// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_text::{char_width, is_emoji_modifier, is_regional_indicator, is_zero_width};

#[test]
fn width_ascii_combining_cjk_fullwidth_emoji_and_zero_width() {
    assert_eq!(char_width('A'), 1);
    assert_eq!(char_width(' '), 1);
    assert_eq!(char_width('\n'), 0);
    assert_eq!(char_width('\0'), 0);
    assert_eq!(char_width('\u{0301}'), 0);
    assert!(is_zero_width('\u{0301}'));
    assert_eq!(char_width('中'), 2);
    assert_eq!(char_width('Ａ'), 2);
    assert_eq!(char_width('한'), 2);
    assert_eq!(char_width('😀'), 2);
    assert_eq!(char_width('\u{200D}'), 0);
    assert!(is_zero_width('\u{200D}'));
    assert_eq!(char_width('\u{FE0F}'), 0);
    assert!(is_zero_width('\u{FE0F}'));
    assert_eq!(char_width('\u{FE00}'), 0);
    assert_eq!(char_width('\u{E0100}'), 0);
    assert_eq!(char_width('\u{200B}'), 0);
    assert_eq!(char_width('\u{2066}'), 0);
    assert!(is_regional_indicator('\u{1F1E6}'));
    assert!(!is_regional_indicator('A'));
    assert_eq!(char_width('\u{1F1E6}'), 2);
}

#[test]
fn width_controls_and_format_scalars_are_zero() {
    for ch in [
        '\u{0}', '\t', '\n', '\u{7F}', '\u{9F}', '\u{AD}', '\u{180E}', '\u{200B}', '\u{202E}',
        '\u{2066}', '\u{FEFF}',
    ] {
        assert_eq!(char_width(ch), 0);
        assert!(is_zero_width(ch));
    }
}

#[test]
fn width_keycap_tag_and_variation_scalars_are_zero() {
    for ch in [
        '\u{20E3}',
        '\u{FE0E}',
        '\u{FE0F}',
        '\u{E0020}',
        '\u{E0067}',
        '\u{E007F}',
        '\u{E0100}',
    ] {
        assert_eq!(char_width(ch), 0);
        assert!(is_zero_width(ch));
    }
}

#[test]
fn emoji_modifiers_predicate_and_width() {
    assert!(!is_emoji_modifier('\u{1F3FA}'));
    assert!(is_emoji_modifier('\u{1F3FB}'));
    assert!(is_emoji_modifier('🏽'));
    assert!(is_emoji_modifier('\u{1F3FF}'));
    assert!(!is_emoji_modifier('\u{1F400}'));
    assert!(!is_emoji_modifier('A'));
    for modifier in ['\u{1F3FB}', '\u{1F3FD}', '\u{1F3FF}'] {
        assert_eq!(char_width(modifier), 2);
        assert!(!is_zero_width(modifier));
    }
}
