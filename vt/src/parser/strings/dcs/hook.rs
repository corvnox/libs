// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS hook completion.

use crate::parser::parser::Parser;
use crate::parser::state::State;
use crate::perform::Perform;

impl Parser {
    pub(super) fn dcs_hook_finish(&mut self, sink: &mut impl Perform, final_byte: u8) {
        let params = self.params.finish();
        if self.params.overflowed() {
            self.enter_dcs_ignore();
            return;
        }
        sink.dcs_hook(&params, &self.intermediates, self.private, final_byte);
        self.reset_sequence();
        self.dcs_count = 0;
        self.dcs_overflow = false;
        self.state = State::DcsPassthrough;
    }
}
