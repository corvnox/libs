// SPDX-License-Identifier: GPL-3.0-or-later

//! Callback sink invoked by the streaming parser.

/// Semantic actions produced while advancing the parser over input bytes.
pub trait Perform {
    /// Prints one decoded Unicode scalar value.
    fn print(&mut self, ch: char);
    /// Executes a C0 control byte.
    fn execute(&mut self, byte: u8);
    /// Dispatches a complete CSI sequence.
    fn csi_dispatch(
        &mut self,
        params: &crate::params::Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    );
    /// Dispatches a complete two-byte or intermediate ESC sequence.
    fn esc_dispatch(&mut self, intermediates: &[u8], final_byte: u8);
    /// Dispatches a complete OSC string.
    fn osc_dispatch(&mut self, number: u32, payload: &[u8]);
    /// Starts a DCS payload after a valid header.
    fn dcs_hook(
        &mut self,
        _params: &crate::params::Params,
        _intermediates: &[u8],
        _private: Option<u8>,
        _final_byte: u8,
    ) {
    }
    /// Receives one DCS payload byte.
    fn dcs_put(&mut self, _byte: u8) {}
    /// Completes a DCS payload after a clean ST terminator.
    fn dcs_unhook(&mut self) {}
    /// Reports an aborted or over-limit DCS payload.
    fn dcs_abort(&mut self) {}
    /// Starts an APC payload.
    fn apc_start(&mut self) {}
    /// Receives one APC payload byte.
    fn apc_put(&mut self, _byte: u8) {}
    /// Completes an APC payload after a clean ST terminator.
    fn apc_end(&mut self) {}
    /// Reports an aborted or over-limit APC payload.
    fn apc_abort(&mut self) {}
}
