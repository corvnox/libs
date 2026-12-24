// SPDX-License-Identifier: GPL-3.0-or-later

#![no_main]

use libfuzzer_sys::fuzz_target;

use corvnox_vt::{Params, Parser, ParserLimits, Perform};

#[derive(Default)]
struct Sink {
    prints: u64,
    controls: u64,
    csi: u64,
    esc: u64,
    osc: u64,
}

impl Perform for Sink {
    fn print(&mut self, _ch: char) {
        self.prints = self.prints.saturating_add(1);
    }

    fn execute(&mut self, _byte: u8) {
        self.controls = self.controls.saturating_add(1);
    }

    fn csi_dispatch(
        &mut self,
        _params: &Params,
        _intermediates: &[u8],
        _private: Option<u8>,
        _final_byte: u8,
    ) {
        self.csi = self.csi.saturating_add(1);
    }

    fn esc_dispatch(&mut self, _intermediates: &[u8], _final_byte: u8) {
        self.esc = self.esc.saturating_add(1);
    }

    fn osc_dispatch(&mut self, _number: u32, _payload: &[u8]) {
        self.osc = self.osc.saturating_add(1);
    }
}

fuzz_target!(|data: &[u8]| {
    let mut parser = Parser::new(ParserLimits::default());
    let mut sink = Sink::default();
    parser.advance(&mut sink, data);
    let mut tight = Parser::new(ParserLimits {
        max_params: 1,
        max_subparams: 1,
        max_param_value: 15,
        max_intermediates: 0,
        max_osc_bytes: 16,
        max_dcs_bytes: 16,
        max_apc_bytes: 16,
    });
    let mut sink2 = Sink::default();
    tight.advance(&mut sink2, data);
    let _ = (sink.prints, sink.controls, sink.csi, sink.esc, sink.osc);
});
