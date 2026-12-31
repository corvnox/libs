// SPDX-License-Identifier: GPL-3.0-or-later

//! Invalid UTF-8 recovery and parser reset behavior.

use crate::common::event::Event;
use crate::common::runner::run_default;
use crate::common::sink::RecordingSink;
use crate::fixtures::REPLACEMENT;
use corvnox_vt::Parser;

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
