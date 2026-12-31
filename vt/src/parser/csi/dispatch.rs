// SPDX-License-Identifier: GPL-3.0-or-later

//! CSI byte dispatch by parser state.

use crate::parser::parser::Parser;
use crate::parser::state::State;
use crate::perform::Perform;

impl Parser {
    pub(crate) fn csi_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            0x1B => {
                self.reset_sequence();
                self.state = State::Escape;
                return;
            }
            0x18 | 0x1A => {
                sink.execute(byte);
                self.reset_sequence();
                self.state = State::Ground;
                return;
            }
            0x00..=0x17 | 0x19 | 0x1C..=0x1F => {
                sink.execute(byte);
                return;
            }
            0x7F => return,
            _ => {}
        }
        if byte >= 0x80 {
            return;
        }
        match self.state {
            State::CsiEntry => self.csi_entry(sink, byte),
            State::CsiParam => self.csi_param(sink, byte),
            State::CsiIntermediate => self.csi_intermediate(sink, byte),
            State::CsiIgnore => self.csi_ignore(byte),
            _ => {}
        }
    }
}
