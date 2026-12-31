// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS abort handling and reset behavior.

use crate::common::event::Event;
use crate::common::runner::run_default;
use crate::event_fixture::dcs_hook;

#[test]
fn can_and_sub_abort_dcs() {
    assert_eq!(
        run_default(b"\x1bPqab\x18x"),
        vec![
            dcs_hook(vec![], vec![], None, b'q'),
            Event::DcsPut(b'a'),
            Event::DcsPut(b'b'),
            Event::Execute(0x18),
            Event::DcsAbort,
            Event::Print('x'),
        ]
    );
    assert_eq!(
        run_default(b"\x1bPqab\x1ax"),
        vec![
            dcs_hook(vec![], vec![], None, b'q'),
            Event::DcsPut(b'a'),
            Event::DcsPut(b'b'),
            Event::Execute(0x1A),
            Event::DcsAbort,
            Event::Print('x'),
        ]
    );
}

#[test]
fn st_terminates_and_other_esc_aborts() {
    assert_eq!(
        run_default(b"\x1bPqab\x1b7"),
        vec![
            dcs_hook(vec![], vec![], None, b'q'),
            Event::DcsPut(b'a'),
            Event::DcsPut(b'b'),
            Event::DcsAbort,
            Event::Esc {
                intermediates: vec![],
                final_byte: b'7',
            },
        ]
    );
    assert_eq!(
        run_default(b"\x1bP1\x1b[2J"),
        vec![Event::Csi {
            params: vec![vec![2]],
            intermediates: vec![],
            private: None,
            final_byte: b'J',
        }]
    );
}

#[test]
fn esc_across_chunk_still_unhooks() {
    let mut parser = corvnox_vt::Parser::default();
    let mut sink = crate::common::sink::RecordingSink::default();
    parser.advance(&mut sink, b"\x1bPqab\x1b");
    parser.advance(&mut sink, b"\\");
    assert_eq!(
        sink.events,
        vec![
            dcs_hook(vec![], vec![], None, b'q'),
            Event::DcsPut(b'a'),
            Event::DcsPut(b'b'),
            Event::DcsUnhook,
        ]
    );
}

#[test]
fn reset_aborts_open_dcs() {
    let mut parser = corvnox_vt::Parser::default();
    let mut sink = crate::common::sink::RecordingSink::default();
    parser.advance(&mut sink, b"\x1bPqab");
    parser.reset(&mut sink);
    let saw_abort = sink
        .events
        .iter()
        .any(|event| matches!(event, Event::DcsAbort));
    assert!(saw_abort);
}
