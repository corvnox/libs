// SPDX-License-Identifier: GPL-3.0-or-later

//! Parser state and construction.

use alloc::vec::Vec;

use corvnox_text::Utf8Decoder;

use crate::limits::ParserLimits;
use crate::params::ParamsBuilder;
use crate::parser::state::State;

/// Streaming VT parser over arbitrary input chunks.
pub struct Parser {
    pub(crate) state: State,
    pub(crate) params: ParamsBuilder,
    pub(crate) intermediates: Vec<u8>,
    pub(crate) private: Option<u8>,
    pub(crate) osc_buf: Vec<u8>,
    pub(crate) osc_overflow: bool,
    pub(crate) dcs_count: usize,
    pub(crate) dcs_overflow: bool,
    pub(crate) apc_count: usize,
    pub(crate) apc_aborted: bool,
    pub(crate) limits: ParserLimits,
    pub(crate) utf8: Utf8Decoder,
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
}

impl Default for Parser {
    fn default() -> Self {
        Self::new(ParserLimits::default())
    }
}
