// SPDX-License-Identifier: GPL-3.0-or-later

//! APC abort handling.

use crate::common::event::Event;
use crate::common::runner::run_default;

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
    let mut sink = crate::common::sink::RecordingSink::default();
    parser.advance(&mut sink, b"\x1b_abc");
    parser.reset(&mut sink);
    assert!(
        sink.events
            .iter()
            .any(|event| matches!(event, Event::ApcAbort))
    );
}
