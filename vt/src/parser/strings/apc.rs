// SPDX-License-Identifier: GPL-3.0-or-later

//! APC payload streaming, clean termination and abort handling.

use crate::perform::Perform;

use crate::parser::parser::Parser;
use crate::parser::state::State;

impl Parser {
    pub(crate) fn apc_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        match self.state {
            State::ApcString => match byte {
                0x1B => self.state = State::ApcEscape,
                0x18 | 0x1A => {
                    sink.execute(byte);
                    self.abort_apc(sink);
                    self.reset_apc();
                    self.reset_sequence();
                    self.state = State::Ground;
                }
                _ => self.apc_put_byte(sink, byte),
            },
            State::ApcEscape => match byte {
                0x5C => {
                    if !self.apc_aborted {
                        sink.apc_end();
                    }
                    self.reset_apc();
                    self.reset_sequence();
                    self.state = State::Ground;
                }
                0x18 | 0x1A => {
                    sink.execute(byte);
                    self.abort_apc(sink);
                    self.reset_apc();
                    self.reset_sequence();
                    self.state = State::Ground;
                }
                _ => {
                    self.abort_apc(sink);
                    self.reset_apc();
                    self.reset_sequence();
                    self.state = State::Escape;
                    self.escape_byte(sink, byte);
                }
            },
            _ => {}
        }
    }

    fn apc_put_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        if self.apc_aborted {
            return;
        }
        if self.apc_count >= self.limits.max_apc_bytes {
            self.apc_aborted = true;
            sink.apc_abort();
            return;
        }
        self.apc_count = self.apc_count.saturating_add(1);
        sink.apc_put(byte);
    }

    fn abort_apc(&mut self, sink: &mut impl Perform) {
        if !self.apc_aborted {
            self.apc_aborted = true;
            sink.apc_abort();
        }
    }

    fn reset_apc(&mut self) {
        self.apc_count = 0;
        self.apc_aborted = false;
    }
}
