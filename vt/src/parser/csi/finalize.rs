// SPDX-License-Identifier: GPL-3.0-or-later

//! CSI completion and dispatch.

use crate::parser::parser::Parser;
use crate::parser::state::State;
use crate::perform::Perform;

impl Parser {
    pub(super) fn csi_finish(&mut self, sink: &mut impl Perform, final_byte: u8) {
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
}
