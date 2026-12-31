// SPDX-License-Identifier: GPL-3.0-or-later

//! Parser reset and sequence buffer lifecycle.

use crate::parser::state::State;
use crate::perform::Perform;

use super::model::Parser;

impl Parser {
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

    pub(crate) fn reset_sequence(&mut self) {
        self.params.reset();
        self.intermediates.clear();
        self.private = None;
    }

    pub(crate) fn push_intermediate(&mut self, byte: u8) {
        let max = self.limits.max_intermediates;
        if self.intermediates.len() < max {
            self.intermediates.push(byte);
        }
    }
}
