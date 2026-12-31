// SPDX-License-Identifier: GPL-3.0-or-later

//! Escape-intermediate byte handling.

use crate::parser::parser::Parser;
use crate::parser::state::State;
use crate::perform::Perform;

impl Parser {
    pub(crate) fn escape_intermediate_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            0x1B => {
                self.reset_sequence();
                self.state = State::Escape;
            }
            0x18 | 0x1A => {
                sink.execute(byte);
                self.reset_sequence();
                self.state = State::Ground;
            }
            0x00..=0x17 | 0x19 | 0x1C..=0x1F => sink.execute(byte),
            0x7F => {}
            0x20..=0x2F => self.push_intermediate(byte),
            0x30..=0x7E => {
                sink.esc_dispatch(&self.intermediates, byte);
                self.reset_sequence();
                self.state = State::Ground;
            }
            _ => {}
        }
    }
}
