// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::event::Event;
use common::runner::{run, run_default};
use corvnox_vt::ParserLimits;

fn esc(intermediates: Vec<u8>, final_byte: u8) -> Event {
    Event::Esc {
        intermediates,
        final_byte,
    }
}

#[test]
fn simple_final_bytes_dispatch() {
    for final_byte in *b"78DEHMc~:" {
        let mut input = vec![0x1B];
        input.push(final_byte);
        assert_eq!(run_default(&input), vec![esc(vec![], final_byte)]);
    }
}

#[test]
fn intermediate_sequences_dispatch() {
    assert_eq!(run_default(b"\x1b(0"), vec![esc(vec![b'('], b'0')]);
    assert_eq!(run_default(b"\x1b#8"), vec![esc(vec![b'#'], b'8')]);
    assert_eq!(run_default(b"\x1b(!0"), vec![esc(vec![b'(', b'!'], b'0')]);
}

#[test]
fn intermediate_cap_drops_extras() {
    let limits = ParserLimits {
        max_intermediates: 1,
        ..ParserLimits::default()
    };
    assert_eq!(run(limits, b"\x1b(#8"), vec![esc(vec![b'('], b'8')]);
}

#[test]
fn string_terminator_returns_to_ground() {
    assert!(run_default(b"\x1b\\").is_empty());
    assert_eq!(
        run_default(b"a\x1b\\b"),
        vec![Event::Print('a'), Event::Print('b')]
    );
}

#[test]
fn can_and_sub_abort_escape() {
    assert_eq!(
        run_default(b"\x1b(\x18x"),
        vec![Event::Execute(0x18), Event::Print('x')]
    );
    assert_eq!(
        run_default(b"\x1b(\x1ax"),
        vec![Event::Execute(0x1A), Event::Print('x')]
    );
}

#[test]
fn esc_restarts_escape() {
    assert_eq!(run_default(b"\x1b(\x1bC"), vec![esc(vec![], b'C')]);
}

#[test]
fn controls_and_ignored_bytes_in_escape() {
    assert_eq!(
        run_default(b"\x1b\x077"),
        vec![Event::Execute(0x07), esc(vec![], b'7')]
    );
    assert_eq!(run_default(b"\x1b\x7f7"), vec![esc(vec![], b'7')]);
    assert_eq!(run_default(b"\x1b\xc37"), vec![esc(vec![], b'7')]);
}

#[test]
fn sos_and_pm_ignore_until_st() {
    assert_eq!(run_default(b"\x1bXhello\x1b\\a"), vec![Event::Print('a')]);
    assert_eq!(run_default(b"\x1b^stuff\x1b\\b"), vec![Event::Print('b')]);
    assert_eq!(
        run_default(b"\x1bXhi\x18a"),
        vec![Event::Execute(0x18), Event::Print('a')]
    );
    assert_eq!(
        run_default(b"\x1bXhi\x1b[2J"),
        vec![Event::Csi {
            params: vec![vec![2]],
            intermediates: vec![],
            private: None,
            final_byte: b'J',
        }]
    );
}
