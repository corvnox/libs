// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared replacement constant and split-boundary assertion.

use crate::common::event::Event;
use crate::common::runner::{run_bytewise, run_default};
use crate::common::sink::RecordingSink;
use corvnox_vt::{Parser, ParserLimits};

pub(super) const REPLACEMENT: char = '\u{FFFD}';

pub(super) fn assert_all_splits(bytes: &[u8], expected: &[Event]) {
    assert_eq!(run_default(bytes).as_slice(), expected);
    assert_eq!(
        run_bytewise(ParserLimits::default(), bytes).as_slice(),
        expected
    );
    for split in 0..=bytes.len() {
        let first = bytes.split_at_checked(split).map_or(&[][..], |pair| pair.0);
        let second = bytes.split_at_checked(split).map_or(&[][..], |pair| pair.1);
        let mut parser = Parser::default();
        let mut sink = RecordingSink::default();
        parser.advance(&mut sink, first);
        parser.advance(&mut sink, second);
        assert_eq!(sink.events.as_slice(), expected);
    }
}
