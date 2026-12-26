// SPDX-License-Identifier: GPL-3.0-or-later

//! Resource limits applied while parsing untrusted terminal input.

/// Bounds enforced by the parser for parameters, intermediates and payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParserLimits {
    /// Maximum number of parameter entries per control sequence.
    pub max_params: usize,
    /// Maximum number of subparameters following a primary parameter.
    pub max_subparams: usize,
    /// Largest value a parameter may reach before clamping.
    pub max_param_value: u32,
    /// Maximum number of intermediate bytes collected per sequence.
    pub max_intermediates: usize,
    /// Maximum number of buffered bytes for an OSC string.
    pub max_osc_bytes: usize,
    /// Maximum number of DCS payload bytes accepted.
    pub max_dcs_bytes: usize,
    /// Maximum number of APC payload bytes accepted.
    pub max_apc_bytes: usize,
}

impl Default for ParserLimits {
    fn default() -> Self {
        Self {
            max_params: 32,
            max_subparams: 8,
            max_param_value: 65535,
            max_intermediates: 4,
            max_osc_bytes: 4 * 1024 * 1024,
            max_dcs_bytes: 4 * 1024 * 1024,
            max_apc_bytes: 4 * 1024 * 1024,
        }
    }
}
