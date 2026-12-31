// SPDX-License-Identifier: GPL-3.0-or-later

//! Valid UTF-8 decoding across parser chunk boundaries.

use crate::common::event::Event;
use crate::common::runner::{run_bytewise, run_chunks, run_default};
use crate::fixtures::{REPLACEMENT, assert_all_splits};
use corvnox_vt::ParserLimits;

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
