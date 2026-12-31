// SPDX-License-Identifier: GPL-3.0-or-later

//! APC payload lifecycle and size limits.

use crate::common::event::Event;
use crate::common::runner::{run, run_default};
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
