// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS entry, parameter and intermediate transitions.

use crate::parser::parser::Parser;
use crate::parser::state::State;
use crate::perform::Perform;

impl Parser {
    pub(super) fn dcs_entry(&mut self, sink: &mut impl Perform, byte: u8) {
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

    pub(super) fn dcs_param(&mut self, sink: &mut impl Perform, byte: u8) {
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

    pub(super) fn dcs_intermediate(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            0x20..=0x2F => self.push_intermediate(byte),
            0x40..=0x7E => self.dcs_hook_finish(sink, byte),
            _ => self.enter_dcs_ignore(),
        }
    }

    fn check_dcs_overflow(&mut self) {
        if self.params.overflowed() {
            self.enter_dcs_ignore();
        }
    }

    pub(super) fn enter_dcs_ignore(&mut self) {
        self.reset_sequence();
        self.state = State::DcsIgnore;
    }
}
