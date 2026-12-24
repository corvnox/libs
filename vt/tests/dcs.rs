// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::{Event, run, run_default};
use corvnox_vt::ParserLimits;

fn dcs_hook(
    params: Vec<Vec<u32>>,
    intermediates: Vec<u8>,
    private: Option<u8>,
    final_byte: u8,
) -> Event {
    Event::DcsHook {
        params,
        intermediates,
        private,
        final_byte,
    }
}

#[test]
fn clean_hook_puts_and_unhook() {
    assert_eq!(
        run_default(b"\x1bP1;2qabc\x1b\\"),
        vec![
            dcs_hook(vec![vec![1], vec![2]], vec![], None, b'q'),
            Event::DcsPut(b'a'),
            Event::DcsPut(b'b'),
            Event::DcsPut(b'c'),
            Event::DcsUnhook,
        ]
    );
    assert_eq!(
        run_default(b"\x1bP!q\x1b\\"),
        vec![dcs_hook(vec![], vec![b'!'], None, b'q'), Event::DcsUnhook,]
    );
    assert_eq!(
        run_default(b"\x1bP?1 p\x1b\\"),
        vec![
            dcs_hook(vec![vec![1]], vec![b' '], Some(b'?'), b'p'),
            Event::DcsUnhook,
        ]
    );
}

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
fn cap_overflow_stops_puts_and_aborts_at_st() {
    let limits = ParserLimits {
        max_dcs_bytes: 2,
        ..ParserLimits::default()
    };
    assert_eq!(
        run(limits, b"\x1bPqabcd\x1b\\z"),
        vec![
            dcs_hook(vec![], vec![], None, b'q'),
            Event::DcsPut(b'a'),
            Event::DcsPut(b'b'),
            Event::DcsAbort,
            Event::Print('z'),
        ]
    );
}

#[test]
fn malformed_header_is_ignored_until_st() {
    assert_eq!(run_default(b"\x1bP1?qabc\x1b\\z"), vec![Event::Print('z')]);
    let limits = ParserLimits {
        max_params: 1,
        ..ParserLimits::default()
    };
    assert_eq!(run(limits, b"\x1bP1;2qabc\x1b\\z"), vec![Event::Print('z')]);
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
    let mut sink = common::RecordingSink::default();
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
    let mut sink = common::RecordingSink::default();
    parser.advance(&mut sink, b"\x1bPqab");
    parser.reset(&mut sink);
    let saw_abort = sink
        .events
        .iter()
        .any(|event| matches!(event, Event::DcsAbort));
    assert!(saw_abort);
}
