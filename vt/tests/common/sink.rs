// SPDX-License-Identifier: GPL-3.0-or-later

//! Perform implementation that records semantic events.

use corvnox_vt::{Params, Perform};

use super::event::Event;

#[derive(Default)]
pub struct RecordingSink {
    pub events: Vec<Event>,
}

fn collect_params(params: &Params) -> Vec<Vec<u32>> {
    params.iter().map(|values| values.to_vec()).collect()
}

impl Perform for RecordingSink {
    fn print(&mut self, ch: char) {
        self.events.push(Event::Print(ch));
    }

    fn execute(&mut self, byte: u8) {
        self.events.push(Event::Execute(byte));
    }

    fn csi_dispatch(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    ) {
        self.events.push(Event::Csi {
            params: collect_params(params),
            intermediates: intermediates.to_vec(),
            private,
            final_byte,
        });
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], final_byte: u8) {
        self.events.push(Event::Esc {
            intermediates: intermediates.to_vec(),
            final_byte,
        });
    }

    fn osc_dispatch(&mut self, number: u32, payload: &[u8]) {
        self.events.push(Event::Osc {
            number,
            payload: payload.to_vec(),
        });
    }

    fn dcs_hook(
        &mut self,
        params: &Params,
        intermediates: &[u8],
        private: Option<u8>,
        final_byte: u8,
    ) {
        self.events.push(Event::DcsHook {
            params: collect_params(params),
            intermediates: intermediates.to_vec(),
            private,
            final_byte,
        });
    }

    fn dcs_put(&mut self, byte: u8) {
        self.events.push(Event::DcsPut(byte));
    }

    fn dcs_unhook(&mut self) {
        self.events.push(Event::DcsUnhook);
    }

    fn dcs_abort(&mut self) {
        self.events.push(Event::DcsAbort);
    }

    fn apc_start(&mut self) {
        self.events.push(Event::ApcStart);
    }

    fn apc_put(&mut self, byte: u8) {
        self.events.push(Event::ApcPut(byte));
    }

    fn apc_end(&mut self) {
        self.events.push(Event::ApcEnd);
    }

    fn apc_abort(&mut self) {
        self.events.push(Event::ApcAbort);
    }
}
