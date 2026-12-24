// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::{Event, run, run_default};
use corvnox_vt::ParserLimits;

#[test]
fn start_puts_and_end_on_st() {
    assert_eq!(
        run_default(b"\x1b_payload\x1b\\"),
        vec![
            Event::ApcStart,
            Event::ApcPut(b'p'),
            Event::ApcPut(b'a'),
            Event::ApcPut(b'y'),
            Event::ApcPut(b'l'),
            Event::ApcPut(b'o'),
            Event::ApcPut(b'a'),
            Event::ApcPut(b'd'),
            Event::ApcEnd,
        ]
    );
    assert_eq!(
        run_default(b"\x1b_\x1b\\"),
        vec![Event::ApcStart, Event::ApcEnd]
    );
}

#[test]
fn cap_overflow_aborts_and_never_ends() {
    let limits = ParserLimits {
        max_apc_bytes: 2,
        ..ParserLimits::default()
    };
    assert_eq!(
        run(limits, b"\x1b_abcd\x1b\\z"),
        vec![
            Event::ApcStart,
            Event::ApcPut(b'a'),
            Event::ApcPut(b'b'),
            Event::ApcAbort,
            Event::Print('z'),
        ]
    );
}

#[test]
fn can_and_sub_abort_apc() {
    assert_eq!(
        run_default(b"\x1b_ab\x18x"),
        vec![
            Event::ApcStart,
            Event::ApcPut(b'a'),
            Event::ApcPut(b'b'),
            Event::Execute(0x18),
            Event::ApcAbort,
            Event::Print('x'),
        ]
    );
    assert_eq!(
        run_default(b"\x1b_ab\x1ax"),
        vec![
            Event::ApcStart,
            Event::ApcPut(b'a'),
            Event::ApcPut(b'b'),
            Event::Execute(0x1A),
            Event::ApcAbort,
            Event::Print('x'),
        ]
    );
}

#[test]
fn esc_not_st_aborts_and_reprocesses_as_escape() {
    assert_eq!(
        run_default(b"\x1b_ab\x1b[2J"),
        vec![
            Event::ApcStart,
            Event::ApcPut(b'a'),
            Event::ApcPut(b'b'),
            Event::ApcAbort,
            Event::Csi {
                params: vec![vec![2]],
                intermediates: vec![],
                private: None,
                final_byte: b'J',
            },
        ]
    );
    assert_eq!(
        run_default(b"\x1b_ab\x1b7"),
        vec![
            Event::ApcStart,
            Event::ApcPut(b'a'),
            Event::ApcPut(b'b'),
            Event::ApcAbort,
            Event::Esc {
                intermediates: vec![],
                final_byte: b'7',
            },
        ]
    );
}

#[test]
fn reset_aborts_open_apc() {
    let mut parser = corvnox_vt::Parser::default();
    let mut sink = common::RecordingSink::default();
    parser.advance(&mut sink, b"\x1b_abc");
    parser.reset(&mut sink);
    assert!(
        sink.events
            .iter()
            .any(|event| matches!(event, Event::ApcAbort))
    );
}
