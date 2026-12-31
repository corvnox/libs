// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS header byte dispatch.

use crate::parser::parser::Parser;
use crate::parser::state::State;
use crate::perform::Perform;

impl Parser {
    pub(crate) fn dcs_header_byte(&mut self, sink: &mut impl Perform, byte: u8) {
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
            State::DcsEntry => self.dcs_entry(sink, byte),
            State::DcsParam => self.dcs_param(sink, byte),
            State::DcsIntermediate => self.dcs_intermediate(sink, byte),
            _ => {}
        }
    }
}
