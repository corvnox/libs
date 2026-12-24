// SPDX-License-Identifier: GPL-3.0-or-later

//! Parser core: persistent state, reset and byte dispatch.

use alloc::vec::Vec;

use corvnox_text::Utf8Decoder;

use crate::limits::ParserLimits;
use crate::params::ParamsBuilder;
use crate::perform::Perform;

use super::state::State;

/// Streaming VT parser over arbitrary input chunks.
pub struct Parser {
    pub(super) state: State,
    pub(super) params: ParamsBuilder,
    pub(super) intermediates: Vec<u8>,
    pub(super) private: Option<u8>,
    pub(super) osc_buf: Vec<u8>,
    pub(super) osc_overflow: bool,
    pub(super) dcs_count: usize,
    pub(super) dcs_overflow: bool,
    pub(super) apc_count: usize,
    pub(super) apc_aborted: bool,
    pub(super) limits: ParserLimits,
    pub(super) utf8: Utf8Decoder,
}

impl Parser {
    /// Creates a parser with the given resource limits.
    #[must_use]
    pub fn new(limits: ParserLimits) -> Self {
        Self {
            state: State::Ground,
            params: ParamsBuilder::new(limits),
            intermediates: Vec::new(),
            private: None,
            osc_buf: Vec::new(),
            osc_overflow: false,
            dcs_count: 0,
            dcs_overflow: false,
            apc_count: 0,
            apc_aborted: false,
            limits,
            utf8: Utf8Decoder::new(),
        }
    }

    /// Resets parser state and sequence buffers while keeping limits.
    ///
    /// If a DCS or APC payload is open, the sink receives the matching abort
    /// callback so neither consumer is left in an unfinished state.
    pub fn reset(&mut self, sink: &mut impl Perform) {
        match self.state {
            State::DcsPassthrough | State::DcsEscape => sink.dcs_abort(),
            State::ApcString | State::ApcEscape => sink.apc_abort(),
            _ => {}
        }
        self.state = State::Ground;
        self.params.reset();
        self.intermediates.clear();
        self.private = None;
        self.osc_buf.clear();
        self.osc_overflow = false;
        self.dcs_count = 0;
        self.dcs_overflow = false;
        self.apc_count = 0;
        self.apc_aborted = false;
        self.utf8.reset();
    }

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

    pub(super) fn reset_sequence(&mut self) {
        self.params.reset();
        self.intermediates.clear();
        self.private = None;
    }

    pub(super) fn push_intermediate(&mut self, byte: u8) {
        let max = self.limits.max_intermediates;
        if self.intermediates.len() < max {
            self.intermediates.push(byte);
        }
    }
}

impl Default for Parser {
    fn default() -> Self {
        Self::new(ParserLimits::default())
    }
}
