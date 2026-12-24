// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::{Event, RecordingSink, run_bytewise, run_chunks, run_default};
use corvnox_vt::{Parser, ParserLimits};

const REPLACEMENT: char = '\u{FFFD}';

fn assert_all_splits(bytes: &[u8], expected: &[Event]) {
    assert_eq!(run_default(bytes).as_slice(), expected);
    assert_eq!(
        run_bytewise(ParserLimits::default(), bytes).as_slice(),
        expected
    );
    for split in 0..=bytes.len() {
        let first = bytes.split_at_checked(split).map_or(&[][..], |pair| pair.0);
        let second = bytes.split_at_checked(split).map_or(&[][..], |pair| pair.1);
        let mut parser = Parser::default();
        let mut sink = RecordingSink::default();
        parser.advance(&mut sink, first);
        parser.advance(&mut sink, second);
        assert_eq!(sink.events.as_slice(), expected);
    }
}

#[test]
fn ascii_controls_and_del() {
    assert_eq!(
        run_default(b"AB").as_slice(),
        &[Event::Print('A'), Event::Print('B')]
    );
    assert_eq!(
        run_default(b"A\x00B\x7fC").as_slice(),
        &[
            Event::Print('A'),
            Event::Execute(0x00),
            Event::Print('B'),
            Event::Print('C'),
        ]
    );
    assert_eq!(
        run_default(&[0x85]).as_slice(),
        &[Event::Print(REPLACEMENT)]
    );
}

#[test]
fn multibyte_chars_split_across_every_boundary() {
    assert_all_splits(b"\xc3\xa9", &[Event::Print('\u{e9}')]);
    assert_all_splits(b"\xe2\x82\xac", &[Event::Print('\u{20ac}')]);
    assert_all_splits(b"\xf0\x9f\x98\x80", &[Event::Print('\u{1f600}')]);
    let mut mixed = Vec::new();
    mixed.extend_from_slice("a\u{e9}\u{20ac}\u{1f600}b".as_bytes());
    assert_all_splits(
        &mixed,
        &[
            Event::Print('a'),
            Event::Print('\u{e9}'),
            Event::Print('\u{20ac}'),
            Event::Print('\u{1f600}'),
            Event::Print('b'),
        ],
    );
}

#[test]
fn invalid_sequences_emit_replacement() {
    assert_eq!(
        run_default(&[0xC0, 0xAF]).as_slice(),
        &[Event::Print(REPLACEMENT), Event::Print(REPLACEMENT)]
    );
    assert_eq!(
        run_default(&[0xE0, 0x80, 0x80]).as_slice(),
        &[Event::Print(REPLACEMENT)]
    );
    assert_eq!(
        run_default(&[0xED, 0xA0, 0x80]).as_slice(),
        &[Event::Print(REPLACEMENT)]
    );
    assert_eq!(
        run_default(&[0xF4, 0x90, 0x80, 0x80]).as_slice(),
        &[Event::Print(REPLACEMENT)]
    );
    assert_eq!(
        run_default(&[0xFF]).as_slice(),
        &[Event::Print(REPLACEMENT)]
    );
    assert_eq!(
        run_default(b"\xc3A").as_slice(),
        &[Event::Print(REPLACEMENT), Event::Print('A')]
    );
}

#[test]
fn pending_utf8_then_control_or_escape() {
    assert_eq!(
        run_default(b"\xc3\x1b[2J").as_slice(),
        &[
            Event::Print(REPLACEMENT),
            Event::Csi {
                params: vec![vec![2]],
                intermediates: vec![],
                private: None,
                final_byte: b'J',
            },
        ]
    );
    assert_eq!(
        run_default(b"\xe2\x82\x07").as_slice(),
        &[Event::Print(REPLACEMENT), Event::Execute(0x07)]
    );
    assert_eq!(
        run_default(b"\xf0\x9f\x98\x1b7").as_slice(),
        &[
            Event::Print(REPLACEMENT),
            Event::Esc {
                intermediates: vec![],
                final_byte: b'7',
            },
        ]
    );
}

#[test]
fn mixed_stream_is_chunk_boundary_independent() {
    let mut stream = Vec::new();
    stream.extend_from_slice(b"hi ");
    stream.extend_from_slice("\u{e9}\u{20ac}\u{1f600}".as_bytes());
    stream.extend_from_slice(b"\x1b[1;2;3H");
    stream.extend_from_slice(b"\x1b[38:2::1:2:3m");
    stream.extend_from_slice(b"\x1b]0;caf\xc3\xa9\x07");
    stream.extend_from_slice(b"\x1bPqpayload\x1b\\");
    stream.extend_from_slice(b"\x1b_apcdata\x1b\\");
    stream.extend_from_slice(b"\x1b7\x1b(0\x07z");
    let expected = run_default(&stream);
    assert!(!expected.is_empty());
    assert_eq!(run_bytewise(ParserLimits::default(), &stream), expected);
    for size in [2, 3, 5, 8] {
        assert_eq!(run_chunks(ParserLimits::default(), &stream, size), expected);
    }
}

#[test]
fn reset_clears_state_and_decoder() {
    let mut parser = Parser::default();
    let mut sink = RecordingSink::default();
    parser.advance(&mut sink, b"\xc3\x1b]0;abc");
    parser.reset(&mut sink);
    parser.advance(&mut sink, b"ok");
    assert_eq!(
        sink.events,
        vec![
            Event::Print(REPLACEMENT),
            Event::Print('o'),
            Event::Print('k'),
        ]
    );
}
