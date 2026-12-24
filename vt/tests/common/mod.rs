// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(dead_code)]

use corvnox_vt::{Params, Parser, ParserLimits, Perform};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Print(char),
    Execute(u8),
    Csi {
        params: Vec<Vec<u32>>,
        intermediates: Vec<u8>,
        private: Option<u8>,
        final_byte: u8,
    },
    Esc {
        intermediates: Vec<u8>,
        final_byte: u8,
    },
    Osc {
        number: u32,
        payload: Vec<u8>,
    },
    DcsHook {
        params: Vec<Vec<u32>>,
        intermediates: Vec<u8>,
        private: Option<u8>,
        final_byte: u8,
    },
    DcsPut(u8),
    DcsUnhook,
    DcsAbort,
    ApcStart,
    ApcPut(u8),
    ApcEnd,
    ApcAbort,
}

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

pub fn run(limits: ParserLimits, bytes: &[u8]) -> Vec<Event> {
    let mut parser = Parser::new(limits);
    let mut sink = RecordingSink::default();
    parser.advance(&mut sink, bytes);
    sink.events
}

pub fn run_default(bytes: &[u8]) -> Vec<Event> {
    run(ParserLimits::default(), bytes)
}

pub fn run_bytewise(limits: ParserLimits, bytes: &[u8]) -> Vec<Event> {
    let mut parser = Parser::new(limits);
    let mut sink = RecordingSink::default();
    for byte in bytes {
        parser.advance(&mut sink, core::slice::from_ref(byte));
    }
    sink.events
}

pub fn run_chunks(limits: ParserLimits, bytes: &[u8], size: usize) -> Vec<Event> {
    let mut parser = Parser::new(limits);
    let mut sink = RecordingSink::default();
    let chunk_size = size.max(1);
    for chunk in bytes.chunks(chunk_size) {
        parser.advance(&mut sink, chunk);
    }
    sink.events
}

pub fn run_unchunked(limits: ParserLimits, bytes: &[u8]) -> Vec<Event> {
    let mut parser = Parser::new(limits);
    let mut sink = RecordingSink::default();
    parser.advance(&mut sink, bytes);
    sink.events
}
