// SPDX-License-Identifier: GPL-3.0-or-later

//! Invalid UTF-8 rejection and recovery tests.

use corvnox_text::{Utf8Decoder, Utf8Step};

use crate::fixtures::{INVALID, PENDING};

#[test]
fn utf8_rejects_invalid_leads_and_continuations() {
    let mut decoder = Utf8Decoder::new();
    for byte in [0x80, 0xBF, 0xC0, 0xC1, 0xF5, 0xFF] {
        assert_eq!(decoder.feed(byte), INVALID);
        assert!(!decoder.is_pending());
    }
    assert_eq!(decoder.feed(0xE2), PENDING);
    assert_eq!(decoder.feed(0x28), INVALID);
    assert!(!decoder.is_pending());
    assert_eq!(decoder.feed(0xA1), INVALID);
}

#[test]
fn utf8_rejects_overlong_surrogate_and_out_of_range() {
    let mut decoder = Utf8Decoder::new();
    assert_eq!(decoder.feed(0xE0), PENDING);
    assert_eq!(decoder.feed(0x80), PENDING);
    assert_eq!(decoder.feed(0x80), INVALID);
    assert!(!decoder.is_pending());

    assert_eq!(decoder.feed(0xF0), PENDING);
    assert_eq!(decoder.feed(0x80), PENDING);
    assert_eq!(decoder.feed(0x80), PENDING);
    assert_eq!(decoder.feed(0x80), INVALID);

    assert_eq!(decoder.feed(0xED), PENDING);
    assert_eq!(decoder.feed(0xA0), PENDING);
    assert_eq!(decoder.feed(0x80), INVALID);

    assert_eq!(decoder.feed(0xF4), PENDING);
    assert_eq!(decoder.feed(0x90), PENDING);
    assert_eq!(decoder.feed(0x80), PENDING);
    assert_eq!(decoder.feed(0x80), INVALID);
}

#[test]
fn utf8_incomplete_sequence_then_ascii_recovers() {
    let mut decoder = Utf8Decoder::new();
    assert_eq!(decoder.feed(0xE2), PENDING);
    assert!(decoder.is_pending());
    assert_eq!(decoder.feed(b'A'), INVALID);
    assert!(!decoder.is_pending());
    assert_eq!(decoder.feed(b'B'), Utf8Step::Char('B'));

    assert_eq!(decoder.feed(0xC3), PENDING);
    assert_eq!(decoder.feed(b'x'), INVALID);
    assert!(!decoder.is_pending());
    decoder.reset();
    assert!(!decoder.is_pending());
}
