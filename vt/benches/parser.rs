// SPDX-License-Identifier: GPL-3.0-or-later

use std::hint::black_box;
use std::time::Instant;

use corvnox_vt::{Params, Parser, ParserLimits, Perform};

#[derive(Default)]
struct Sink {
    prints: u64,
    controls: u64,
    csi: u64,
}

impl Perform for Sink {
    fn print(&mut self, _ch: char) {
        self.prints += 1;
    }

    fn execute(&mut self, _byte: u8) {
        self.controls += 1;
    }

    fn csi_dispatch(
        &mut self,
        _params: &Params,
        _intermediates: &[u8],
        _private: Option<u8>,
        _final_byte: u8,
    ) {
        self.csi += 1;
    }

    fn esc_dispatch(&mut self, _intermediates: &[u8], _final_byte: u8) {}

    fn osc_dispatch(&mut self, _number: u32, _payload: &[u8]) {}
}

fn main() {
    let mut payload = Vec::new();
    for _ in 0..1_000 {
        payload.extend_from_slice(
            b"plain text \x1b[31mred\x1b[0m \xe2\x82\xac \xf0\x9f\x98\x80 \x1b]0;title\x07\r\n",
        );
    }
    let runs = 20;
    let mut parser = Parser::new(ParserLimits::default());
    let mut sink = Sink::default();
    let start = Instant::now();
    for _ in 0..runs {
        parser.advance(&mut sink, &payload);
    }
    let elapsed = start.elapsed();
    let bytes = payload.len() * runs;
    black_box((sink.prints, sink.controls, sink.csi));
    println!(
        "vt_parser: {bytes} bytes, {:.2} ms, {:.2} MiB/s",
        elapsed.as_secs_f64() * 1000.0,
        bytes as f64 / (1024.0 * 1024.0) / elapsed.as_secs_f64()
    );
}
