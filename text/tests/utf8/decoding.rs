// SPDX-License-Identifier: GPL-3.0-or-later

//! Valid multibyte and streaming decoder behavior.

use corvnox_text::{Utf8Decoder, Utf8Step};

use crate::fixtures::PENDING;

fn assert_splits(ch: char) {
    let mut buf = [0u8; 4];
    let bytes = ch.encode_utf8(&mut buf).as_bytes();
    for split in 0..bytes.len() {
        let mut decoder = Utf8Decoder::new();
        for &byte in &bytes[..split] {
            assert_eq!(decoder.feed(byte), PENDING);
            assert!(decoder.is_pending());
        }
        let mut step = PENDING;
        for &byte in &bytes[split..] {
            step = decoder.feed(byte);
        }
        assert_eq!(step, Utf8Step::Char(ch));
        assert!(!decoder.is_pending());
    }
}

#[test]
fn utf8_decodes_multibyte_chars_at_every_boundary() {
    for ch in ['é', '€', '𝄞'] {
        assert_splits(ch);
    }
    let mut decoder = Utf8Decoder::new();
    assert_eq!(decoder.feed(0xC3), PENDING);
    assert_eq!(decoder.feed(0xA9), Utf8Step::Char('é'));
    assert!(!decoder.is_pending());
    assert_eq!(decoder.feed(0xE2), PENDING);
    assert_eq!(decoder.feed(0x82), PENDING);
    assert_eq!(decoder.feed(0xAC), Utf8Step::Char('€'));
    assert_eq!(decoder.feed(0xF0), PENDING);
    assert_eq!(decoder.feed(0x9D), PENDING);
    assert_eq!(decoder.feed(0x84), PENDING);
    assert_eq!(decoder.feed(0x9E), Utf8Step::Char('𝄞'));
}

#[test]
fn utf8_streams_ascii_and_multibyte_together() {
    let input = "Aé€𝄞Z";
    let mut decoder = Utf8Decoder::default();
    let mut chars = String::new();
    for byte in input.bytes() {
        if let Utf8Step::Char(ch) = decoder.feed(byte) {
            chars.push(ch);
        }
    }
    assert_eq!(chars, input);
    assert!(!decoder.is_pending());
    assert_eq!(decoder.feed(0), Utf8Step::Char('\0'));
}
