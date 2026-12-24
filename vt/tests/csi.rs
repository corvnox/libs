// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::{Event, run, run_default};
use corvnox_vt::ParserLimits;

fn csi(
    params: Vec<Vec<u32>>,
    intermediates: Vec<u8>,
    private: Option<u8>,
    final_byte: u8,
) -> Event {
    Event::Csi {
        params,
        intermediates,
        private,
        final_byte,
    }
}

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
