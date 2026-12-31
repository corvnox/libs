// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS hook execution, payload limits and malformed headers.

use crate::common::event::Event;
use crate::common::runner::{run, run_default};
use crate::event_fixture::dcs_hook;
use corvnox_vt::ParserLimits;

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
