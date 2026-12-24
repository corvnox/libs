// SPDX-License-Identifier: GPL-3.0-or-later

//! CSI sequence parsing: entry, parameters, intermediates and ignore drain.

use crate::perform::Perform;

use super::parser::Parser;
use super::state::State;

impl Parser {
    pub(super) fn csi_byte(&mut self, sink: &mut impl Perform, byte: u8) {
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

    fn csi_entry(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            b'<' | b'=' | b'>' | b'?' => {
                self.private = Some(byte);
                self.state = State::CsiParam;
            }
            0x30..=0x39 => {
                self.params.digit(byte - b'0');
                self.state = State::CsiParam;
                self.check_param_overflow();
            }
            b';' => {
                self.params.semicolon();
                self.state = State::CsiParam;
                self.check_param_overflow();
            }
            b':' => {
                self.params.colon();
                self.state = State::CsiParam;
                self.check_param_overflow();
            }
            0x20..=0x2F => {
                self.push_intermediate(byte);
                self.state = State::CsiIntermediate;
            }
            0x40..=0x7E => self.csi_finish(sink, byte),
            _ => self.enter_csi_ignore(),
        }
    }

    fn csi_param(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            0x30..=0x39 => {
                self.params.digit(byte - b'0');
                self.check_param_overflow();
            }
            b';' => {
                self.params.semicolon();
                self.check_param_overflow();
            }
            b':' => {
                self.params.colon();
                self.check_param_overflow();
            }
            0x20..=0x2F => {
                self.push_intermediate(byte);
                self.state = State::CsiIntermediate;
            }
            0x40..=0x7E => self.csi_finish(sink, byte),
            _ => self.enter_csi_ignore(),
        }
    }

    fn csi_intermediate(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            0x20..=0x2F => self.push_intermediate(byte),
            0x40..=0x7E => self.csi_finish(sink, byte),
            _ => self.enter_csi_ignore(),
        }
    }

    fn csi_ignore(&mut self, byte: u8) {
        if (0x40..=0x7E).contains(&byte) {
            self.reset_sequence();
            self.state = State::Ground;
        }
    }

    fn csi_finish(&mut self, sink: &mut impl Perform, final_byte: u8) {
        let params = self.params.finish();
        if self.params.overflowed() {
            self.reset_sequence();
            self.state = State::Ground;
            return;
        }
        sink.csi_dispatch(&params, &self.intermediates, self.private, final_byte);
        self.reset_sequence();
        self.state = State::Ground;
    }

    fn check_param_overflow(&mut self) {
        if self.params.overflowed() {
            self.enter_csi_ignore();
        }
    }

    fn enter_csi_ignore(&mut self) {
        self.reset_sequence();
        self.state = State::CsiIgnore;
    }
}
