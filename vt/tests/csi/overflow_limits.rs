// SPDX-License-Identifier: GPL-3.0-or-later

//! CSI parameter and intermediate overflow limits.

use crate::common::event::Event;
use crate::common::runner::run;
use crate::event_fixture::csi;
use corvnox_vt::ParserLimits;

#[test]
fn param_and_subparam_overflow_ignores_to_final() {
    let limits = ParserLimits {
        max_params: 2,
        ..ParserLimits::default()
    };
    assert_eq!(
        run(limits, b"\x1b[1;2H"),
        vec![csi(vec![vec![1], vec![2]], vec![], None, b'H')]
    );
    assert!(run(limits, b"\x1b[1;2;3H").is_empty());
    assert!(run(limits, b"\x1b[1;2;H").is_empty());
    assert_eq!(
        run(limits, b"\x1b[1;2;3H\x1b[?25h"),
        vec![csi(vec![vec![25]], vec![], Some(b'?'), b'h')]
    );
    assert_eq!(run(limits, b"\x1b[1;2;Hx"), vec![Event::Print('x')]);
    let sub_limits = ParserLimits {
        max_subparams: 2,
        ..ParserLimits::default()
    };
    assert_eq!(
        run(sub_limits, b"\x1b[1:2:3m"),
        vec![csi(vec![vec![1, 2, 3]], vec![], None, b'm')]
    );
    assert!(run(sub_limits, b"\x1b[1:2:3:4m").is_empty());
}

#[test]
fn intermediate_cap_drops_extras() {
    let limits = ParserLimits {
        max_intermediates: 1,
        ..ParserLimits::default()
    };
    assert_eq!(
        run(limits, b"\x1b[!\"p"),
        vec![csi(vec![], vec![b'!'], None, b'p')]
    );
}
