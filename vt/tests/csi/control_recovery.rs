// SPDX-License-Identifier: GPL-3.0-or-later

//! CSI abort, restart, control and malformed-sequence handling.

use crate::common::event::Event;
use crate::common::runner::run_default;
use crate::event_fixture::csi;

#[test]
fn can_and_sub_abort_csi() {
    assert_eq!(
        run_default(b"\x1b[1;2\x18x"),
        vec![Event::Execute(0x18), Event::Print('x')]
    );
    assert_eq!(
        run_default(b"\x1b[1;2\x1ax"),
        vec![Event::Execute(0x1A), Event::Print('x')]
    );
}

#[test]
fn esc_restarts_csi() {
    assert_eq!(
        run_default(b"\x1b[1\x1b[2H"),
        vec![csi(vec![vec![2]], vec![], None, b'H')]
    );
    assert_eq!(
        run_default(b"\x1b[?1\x1b7"),
        vec![Event::Esc {
            intermediates: vec![],
            final_byte: b'7',
        }]
    );
}

#[test]
fn controls_del_and_non_ascii_in_csi() {
    assert_eq!(
        run_default(b"\x1b[1\x07;2m"),
        vec![
            Event::Execute(0x07),
            csi(vec![vec![1], vec![2]], vec![], None, b'm'),
        ]
    );
    assert_eq!(
        run_default(b"\x1b[1\x7f;2m"),
        vec![csi(vec![vec![1], vec![2]], vec![], None, b'm')]
    );
    assert_eq!(
        run_default(b"\x1b[1\xc3\xa9m"),
        vec![csi(vec![vec![1]], vec![], None, b'm')]
    );
}

#[test]
fn malformed_csi_moves_to_ignore_until_final() {
    assert_eq!(run_default(b"\x1b[1?hx"), vec![Event::Print('x')]);
    assert_eq!(run_default(b"\x1b[ 1qx"), vec![Event::Print('x')]);
    assert_eq!(run_default(b"\x1b[1<2mx"), vec![Event::Print('x')]);
}
