// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_text::{
    Cluster, ClusterTable, Utf8Decoder, Utf8Step, char_width, is_regional_indicator, is_zero_width,
};

const PENDING: Utf8Step = Utf8Step::Pending;
const INVALID: Utf8Step = Utf8Step::Invalid;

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
fn clusters_join_combining_marks() {
    let mut cluster = Cluster::new('e');
    assert_eq!((cluster.text(), cluster.width()), ("e", 1));
    assert!(cluster.try_push('\u{0301}'));
    assert_eq!((cluster.text(), cluster.width()), ("e\u{0301}", 1));

    let standalone = Cluster::new('\u{0301}');
    assert_eq!((standalone.text(), standalone.width()), ("\u{0301}", 1));
}

#[test]
fn clusters_join_zwj_and_vs16_and_reject_others() {
    let mut emoji = Cluster::new('👩');
    assert_eq!(emoji.width(), 2);
    assert!(emoji.try_push('\u{200D}'));
    assert!(emoji.try_push('💻'));
    assert_eq!((emoji.text(), emoji.width()), ("👩\u{200D}💻", 2));

    let mut heart = Cluster::new('\u{2764}');
    assert_eq!(heart.width(), 1);
    assert!(heart.try_push('\u{FE0F}'));
    assert_eq!((heart.text(), heart.width()), ("\u{2764}\u{FE0F}", 2));

    let mut plain = Cluster::new('a');
    assert_eq!(plain.width(), 1);
    assert!(plain.try_push('\u{FE0E}'));
    assert_eq!((plain.text(), plain.width()), ("a\u{FE0E}", 1));
    assert!(!plain.try_push('b'));
    assert_eq!((plain.text(), plain.width()), ("a\u{FE0E}", 1));
}

#[test]
fn clusters_join_regional_indicator_pair_only() {
    let mut flag = Cluster::new('\u{1F1E6}');
    assert_eq!(flag.width(), 2);
    assert!(flag.try_push('\u{1F1E7}'));
    assert_eq!((flag.text(), flag.width()), ("\u{1F1E6}\u{1F1E7}", 2));
    assert!(!flag.try_push('\u{1F1E8}'));
    assert_eq!(flag.text(), "\u{1F1E6}\u{1F1E7}");
}

#[test]
fn cluster_table_dedupes_by_text() {
    let mut table = ClusterTable::new();
    assert!(table.is_empty());
    assert_eq!(table.len(), 0);
    assert!(table.get(0).is_none());

    let first = table.intern(Cluster::new('a'));
    assert_eq!(first, 0);
    let again = table.intern(Cluster::new('a'));
    assert_eq!(again, 0);
    assert_eq!(table.len(), 1);

    let second = table.intern(Cluster::new('b'));
    assert_eq!(second, 1);
    assert_eq!(table.len(), 2);
    assert_eq!(table.get(1).map(Cluster::text), Some("b"));

    let mut joined = Cluster::new('e');
    assert!(joined.try_push('\u{0301}'));
    let third = table.intern(joined.clone());
    assert_eq!(third, 2);
    assert_eq!(table.intern(joined), 2);
    assert_eq!(table.len(), 3);
    assert_eq!(table.get(2).map(Cluster::width), Some(1));
    assert!(table.get(9).is_none());
}

#[test]
fn cluster_length_is_bounded() {
    let mut cluster = corvnox_text::Cluster::new('a');
    let combining = '\u{0301}';
    for _ in 0..100 {
        let _ = cluster.try_push(combining);
    }
    assert!(cluster.text().len() <= 64);
}
