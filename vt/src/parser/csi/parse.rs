// SPDX-License-Identifier: GPL-3.0-or-later

//! CSI state transitions for entry, parameters and intermediates.

use crate::parser::parser::Parser;
use crate::parser::state::State;
use crate::perform::Perform;

impl Parser {
    pub(super) fn csi_entry(&mut self, sink: &mut impl Perform, byte: u8) {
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

    pub(super) fn csi_param(&mut self, sink: &mut impl Perform, byte: u8) {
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

    pub(super) fn csi_intermediate(&mut self, sink: &mut impl Perform, byte: u8) {
        match byte {
            0x20..=0x2F => self.push_intermediate(byte),
            0x40..=0x7E => self.csi_finish(sink, byte),
            _ => self.enter_csi_ignore(),
        }
    }

    pub(super) fn csi_ignore(&mut self, byte: u8) {
        if (0x40..=0x7E).contains(&byte) {
            self.reset_sequence();
            self.state = State::Ground;
        }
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
