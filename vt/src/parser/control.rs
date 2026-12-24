// SPDX-License-Identifier: GPL-3.0-or-later

//! Ground text handling, UTF-8 dispatch and ESC sequence transitions.

use corvnox_text::Utf8Step;

use crate::perform::Perform;

use super::parser::Parser;
use super::state::State;

impl Parser {
    pub(super) fn ground_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        if byte < 0x80 {
            if self.utf8.is_pending() {
                self.utf8.reset();
                sink.print('\u{FFFD}');
            }
            match byte {
                0x1B => {
                    self.reset_sequence();
                    self.state = State::Escape;
                }
                0x00..=0x1F => sink.execute(byte),
                0x7F => {}
                _ => sink.print(char::from(byte)),
            }
            return;
        }
        match self.utf8.feed(byte) {
            Utf8Step::Pending => {}
            Utf8Step::Char(ch) => sink.print(ch),
            Utf8Step::Invalid => sink.print('\u{FFFD}'),
        }
    }

    pub(super) fn escape_byte(&mut self, sink: &mut impl Perform, byte: u8) {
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

    pub(super) fn escape_intermediate_byte(&mut self, sink: &mut impl Perform, byte: u8) {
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
