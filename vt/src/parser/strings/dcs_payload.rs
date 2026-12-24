// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS payload streaming, abort handling and ignored-header draining.

use crate::perform::Perform;

use crate::parser::parser::Parser;
use crate::parser::state::State;

impl Parser {
    pub(crate) fn dcs_payload_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        match self.state {
            State::DcsPassthrough => match byte {
                0x1B => self.state = State::DcsEscape,
                0x18 | 0x1A => {
                    sink.execute(byte);
                    self.abort_dcs_payload(sink);
                    self.state = State::Ground;
                }
                _ => self.dcs_put_byte(sink, byte),
            },
            State::DcsEscape => match byte {
                0x5C => {
                    if self.dcs_overflow {
                        sink.dcs_abort();
                    } else {
                        sink.dcs_unhook();
                    }
                    self.reset_sequence();
                    self.dcs_count = 0;
                    self.dcs_overflow = false;
                    self.state = State::Ground;
                }
                0x18 | 0x1A => {
                    sink.execute(byte);
                    self.abort_dcs_payload(sink);
                    self.state = State::Ground;
                }
                _ => {
                    self.abort_dcs_payload(sink);
                    self.state = State::Escape;
                    self.escape_byte(sink, byte);
                }
            },
            _ => {}
        }
    }

    fn dcs_put_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        if self.dcs_count >= self.limits.max_dcs_bytes {
            sink.dcs_abort();
            self.dcs_count = 0;
            self.dcs_overflow = false;
            self.reset_sequence();
            self.state = State::DcsIgnore;
            return;
        }
        self.dcs_count = self.dcs_count.saturating_add(1);
        sink.dcs_put(byte);
    }

    fn abort_dcs_payload(&mut self, sink: &mut impl Perform) {
        sink.dcs_abort();
        self.reset_sequence();
        self.dcs_count = 0;
        self.dcs_overflow = false;
    }

    pub(crate) fn dcs_ignore_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        match self.state {
            State::DcsIgnore => match byte {
                0x1B => self.state = State::DcsIgnoreEscape,
                0x18 | 0x1A => {
                    sink.execute(byte);
                    self.reset_sequence();
                    self.state = State::Ground;
                }
                _ => {}
            },
            State::DcsIgnoreEscape => match byte {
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
