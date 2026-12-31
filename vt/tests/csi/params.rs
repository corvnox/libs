// SPDX-License-Identifier: GPL-3.0-or-later

//! CSI parameter parsing, separators and value clamping.

use crate::common::runner::{run, run_default};
use crate::event_fixture::csi;
use corvnox_vt::ParserLimits;

#[test]
fn params_private_and_intermediates() {
    assert_eq!(
        run_default(b"\x1b[?25h"),
        vec![csi(vec![vec![25]], vec![], Some(b'?'), b'h')]
    );
    assert_eq!(
        run_default(b"\x1b[1;2;3H"),
        vec![csi(vec![vec![1], vec![2], vec![3]], vec![], None, b'H')]
    );
    assert_eq!(
        run_default(b"\x1b[38:2::1:2:3m"),
        vec![csi(vec![vec![38, 2, 0, 1, 2, 3]], vec![], None, b'm')]
    );
    assert_eq!(
        run_default(b"\x1b[1 q"),
        vec![csi(vec![vec![1]], vec![b' '], None, b'q')]
    );
    assert_eq!(
        run_default(b"\x1b[!p"),
        vec![csi(vec![], vec![b'!'], None, b'p')]
    );
    assert_eq!(
        run_default(b"\x1b[>0c"),
        vec![csi(vec![vec![0]], vec![], Some(b'>'), b'c')]
    );
}

#[test]
fn empty_params_and_trailing_separators() {
    assert_eq!(
        run_default(b"\x1b[H"),
        vec![csi(vec![], vec![], None, b'H')]
    );
    assert_eq!(
        run_default(b"\x1b[;5H"),
        vec![csi(vec![vec![0], vec![5]], vec![], None, b'H')]
    );
    assert_eq!(
        run_default(b"\x1b[5;H"),
        vec![csi(vec![vec![5], vec![0]], vec![], None, b'H')]
    );
    assert_eq!(
        run_default(b"\x1b[;H"),
        vec![csi(vec![vec![0], vec![0]], vec![], None, b'H')]
    );
    assert_eq!(
        run_default(b"\x1b[38:m"),
        vec![csi(vec![vec![38, 0]], vec![], None, b'm')]
    );
    assert_eq!(
        run_default(b"\x1b[:2m"),
        vec![csi(vec![vec![0, 2]], vec![], None, b'm')]
    );
}

#[test]
fn values_clamp_to_limit() {
    assert_eq!(
        run_default(b"\x1b[999999m"),
        vec![csi(vec![vec![65535]], vec![], None, b'm')]
    );
    let limits = ParserLimits {
        max_param_value: 100,
        ..ParserLimits::default()
    };
    assert_eq!(
        run(limits, b"\x1b[123m"),
        vec![csi(vec![vec![100]], vec![], None, b'm')]
    );
}
