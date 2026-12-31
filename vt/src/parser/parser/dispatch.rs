// SPDX-License-Identifier: GPL-3.0-or-later

//! Byte dispatch across parser states.

use crate::parser::state::State;
use crate::perform::Perform;

use super::model::Parser;

impl Parser {
    /// Advances the parser over a slice of input bytes.
    pub fn advance(&mut self, sink: &mut impl Perform, bytes: &[u8]) {
        for &byte in bytes {
            match self.state {
                State::Ground => self.ground_byte(sink, byte),
                State::Escape => self.escape_byte(sink, byte),
                State::EscapeIntermediate => self.escape_intermediate_byte(sink, byte),
                State::CsiEntry | State::CsiParam | State::CsiIntermediate | State::CsiIgnore => {
                    self.csi_byte(sink, byte)
                }
                State::OscString | State::OscEscape => self.osc_byte(sink, byte),
                State::DcsEntry | State::DcsParam | State::DcsIntermediate => {
                    self.dcs_header_byte(sink, byte);
                }
                State::DcsPassthrough | State::DcsEscape => {
                    self.dcs_payload_byte(sink, byte);
                }
                State::DcsIgnore | State::DcsIgnoreEscape => {
                    self.dcs_ignore_byte(sink, byte);
                }
                State::ApcString | State::ApcEscape => self.apc_byte(sink, byte),
                State::SosPmString | State::SosPmEscape => self.sospm_byte(sink, byte),
            }
        }
    }
}
