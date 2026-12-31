// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::event::Event;
use common::runner::{run, run_default};
use corvnox_vt::ParserLimits;

fn osc(number: u32, payload: &[u8]) -> Event {
    Event::Osc {
        number,
        payload: payload.to_vec(),
    }
}

#[test]
fn bel_and_st_termination() {
    assert_eq!(run_default(b"\x1b]0;title\x07"), vec![osc(0, b"title")]);
    assert_eq!(run_default(b"\x1b]2;title\x1b\\"), vec![osc(2, b"title")]);
    assert_eq!(run_default(b"\x1b]0;a;b\x07"), vec![osc(0, b"a;b")]);
    assert_eq!(run_default(b"\x1b]10;\x07"), vec![osc(10, b"")]);
}

#[test]
fn number_saturates_and_requires_semicolon() {
    assert_eq!(
        run_default(b"\x1b]99999999999999999999;x\x07"),
        vec![osc(u32::MAX, b"x")]
    );
    assert_eq!(run_default(b"\x1b]0\x07"), vec![osc(0, b"")]);
    assert!(run_default(b"\x1b]x;y\x07").is_empty());
    assert!(run_default(b"\x1b];y\x07").is_empty());
    assert!(run_default(b"\x1b]12x;y\x07").is_empty());
}

#[test]
fn payload_preserves_raw_utf8_and_binary() {
    assert_eq!(
        run_default(b"\x1b]0;caf\xc3\xa9\x1b\\"),
        vec![osc(0, &[b'c', b'a', b'f', 0xC3, 0xA9])]
    );
    assert_eq!(
        run_default(b"\x1b]8;;https://x\x07"),
        vec![osc(8, b";https://x")]
    );
    assert_eq!(
        run_default(b"\x1b]0;\x00\x01\x7f\x07"),
        vec![osc(0, &[0x00, 0x01, 0x7F])]
    );
}

#[test]
fn osc_cap_overflow_discards_until_terminator() {
    let limits = ParserLimits {
        max_osc_bytes: 4,
        ..ParserLimits::default()
    };
    assert_eq!(run(limits, b"\x1b]0;abcdef\x07x"), vec![Event::Print('x')]);
    assert_eq!(run(limits, b"\x1b]0;ab\x1b\\"), vec![osc(0, b"ab")]);
    assert_eq!(
        run(limits, b"\x1b]0;abcdef\x07\x1b]0;ok\x07"),
        vec![osc(0, b"ok")]
    );
}

#[test]
fn can_and_sub_abort_osc() {
    assert_eq!(
        run_default(b"\x1b]0;abc\x18x"),
        vec![Event::Execute(0x18), Event::Print('x')]
    );
    assert_eq!(
        run_default(b"\x1b]0;abc\x1ax"),
        vec![Event::Execute(0x1A), Event::Print('x')]
    );
}

#[test]
fn esc_not_followed_by_st_aborts_as_escape() {
    assert_eq!(
        run_default(b"\x1b]0;abc\x1b[2J"),
        vec![Event::Csi {
            params: vec![vec![2]],
            intermediates: vec![],
            private: None,
            final_byte: b'J',
        }]
    );
    assert_eq!(
        run_default(b"\x1b]0;abc\x1b7"),
        vec![Event::Esc {
            intermediates: vec![],
            final_byte: b'7',
        }]
    );
    assert_eq!(
        run_default(b"\x1b]0;abc\x1b\x07"),
        vec![Event::Execute(0x07)]
    );
}
