// SPDX-License-Identifier: GPL-3.0-or-later

//! Escape-state byte handling and final transition.

use crate::parser::parser::Parser;
use crate::parser::state::State;
use crate::perform::Perform;

impl Parser {
    pub(crate) fn escape_byte(&mut self, sink: &mut impl Perform, byte: u8) {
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
            0x20..=0x2F => {
                self.push_intermediate(byte);
                self.state = State::EscapeIntermediate;
            }
            0x30..=0x7E => self.escape_final(sink, byte),
            _ => {}
        }
    }

    fn escape_final(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            b'[' => {
                self.reset_sequence();
                self.state = State::CsiEntry;
            }
            b']' => {
                self.reset_sequence();
                self.osc_buf.clear();
                self.osc_overflow = false;
                self.state = State::OscString;
            }
            b'P' => {
                self.reset_sequence();
                self.dcs_count = 0;
                self.dcs_overflow = false;
                self.state = State::DcsEntry;
            }
            b'_' => {
                self.reset_sequence();
                self.apc_count = 0;
                self.apc_aborted = false;
                sink.apc_start();
                self.state = State::ApcString;
            }
            b'X' | b'^' => {
                self.reset_sequence();
                self.state = State::SosPmString;
            }
            b'\\' => {
                self.reset_sequence();
                self.state = State::Ground;
            }
            _ => {
                sink.esc_dispatch(&self.intermediates, byte);
                self.reset_sequence();
                self.state = State::Ground;
            }
        }
    }
}
