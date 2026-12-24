// SPDX-License-Identifier: GPL-3.0-or-later

//! SOS and PM string draining until ST or an abort byte.

use crate::perform::Perform;

use crate::parser::parser::Parser;
use crate::parser::state::State;

impl Parser {
    pub(crate) fn sospm_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        match self.state {
            State::SosPmString => match byte {
                0x1B => self.state = State::SosPmEscape,
                0x18 | 0x1A => {
                    sink.execute(byte);
                    self.reset_sequence();
                    self.state = State::Ground;
                }
                _ => {}
            },
            State::SosPmEscape => match byte {
                0x5C => {
                    self.reset_sequence();
                    self.state = State::Ground;
                }
                0x18 | 0x1A => {
                    sink.execute(byte);
                    self.reset_sequence();
                    self.state = State::Ground;
                }
                _ => {
                    self.reset_sequence();
                    self.state = State::Escape;
                    self.escape_byte(sink, byte);
                }
            },
            _ => {}
        }
    }
}
