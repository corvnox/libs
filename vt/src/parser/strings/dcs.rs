// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS header parsing, payload streaming and abort handling.

use crate::perform::Perform;

use crate::parser::parser::Parser;
use crate::parser::state::State;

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

    fn dcs_entry(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            b'<' | b'=' | b'>' | b'?' => {
                self.private = Some(byte);
                self.state = State::DcsParam;
            }
            0x30..=0x39 => {
                self.params.digit(byte - b'0');
                self.state = State::DcsParam;
                self.check_dcs_overflow();
            }
            b';' => {
                self.params.semicolon();
                self.state = State::DcsParam;
                self.check_dcs_overflow();
            }
            b':' => {
                self.params.colon();
                self.state = State::DcsParam;
                self.check_dcs_overflow();
            }
            0x20..=0x2F => {
                self.push_intermediate(byte);
                self.state = State::DcsIntermediate;
            }
            0x40..=0x7E => self.dcs_hook_finish(sink, byte),
            _ => self.enter_dcs_ignore(),
        }
    }

    fn dcs_param(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            0x30..=0x39 => {
                self.params.digit(byte - b'0');
                self.check_dcs_overflow();
            }
            b';' => {
                self.params.semicolon();
                self.check_dcs_overflow();
            }
            b':' => {
                self.params.colon();
                self.check_dcs_overflow();
            }
            0x20..=0x2F => {
                self.push_intermediate(byte);
                self.state = State::DcsIntermediate;
            }
            0x40..=0x7E => self.dcs_hook_finish(sink, byte),
            _ => self.enter_dcs_ignore(),
        }
    }

    fn dcs_intermediate(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            0x20..=0x2F => self.push_intermediate(byte),
            0x40..=0x7E => self.dcs_hook_finish(sink, byte),
            _ => self.enter_dcs_ignore(),
        }
    }

    fn dcs_hook_finish(&mut self, sink: &mut impl Perform, final_byte: u8) {
        let params = self.params.finish();
        if self.params.overflowed() {
            self.enter_dcs_ignore();
            return;
        }
        sink.dcs_hook(&params, &self.intermediates, self.private, final_byte);
        self.reset_sequence();
        self.dcs_count = 0;
        self.dcs_overflow = false;
        self.state = State::DcsPassthrough;
    }

    fn check_dcs_overflow(&mut self) {
        if self.params.overflowed() {
            self.enter_dcs_ignore();
        }
    }

    fn enter_dcs_ignore(&mut self) {
        self.reset_sequence();
        self.state = State::DcsIgnore;
    }
}
