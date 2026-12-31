// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::event::Event;
use common::runner::{run_bytewise, run_chunks, run_unchunked};
use corvnox_vt::ParserLimits;

const ALPHABET: &[u8] = b"\x1b[]P_\\X^;:0123456789?<>=\"! mqHh\x07\x18\x1a\x7fcaf\xc3\xa9\xe2\x82\xac\xf0\x9f\x98\x80\x80\xff";

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 32) as u32
    }

    fn pick(&mut self, len: usize) -> usize {
        if len == 0 {
            return 0;
        }
        (self.next() as usize) % len
    }

    fn byte(&mut self) -> u8 {
        if self.next() % 4 == 1 {
            let index = self.pick(ALPHABET.len());
            ALPHABET.get(index).copied().unwrap_or(0)
        } else {
            (self.next() >> 24) as u8
        }
    }
}

fn tight_limits() -> ParserLimits {
    ParserLimits {
        max_params: 2,
        max_subparams: 1,
        max_param_value: 100,
        max_intermediates: 1,
        max_osc_bytes: 8,
        max_dcs_bytes: 4,
        max_apc_bytes: 4,
    }
}

fn feed_random_chunks(limits: ParserLimits, bytes: &[u8], rng: &mut Lcg) -> Vec<Event> {
    let mut parser = corvnox_vt::Parser::new(limits);
    let mut sink = common::sink::RecordingSink::default();
    let mut offset = 0;
    while offset < bytes.len() {
        let remaining = bytes.len().saturating_sub(offset);
        let size = (rng.pick(9)).saturating_add(1).min(remaining);
        let end = offset.saturating_add(size);
        if let Some(chunk) = bytes.get(offset..end) {
            parser.advance(&mut sink, chunk);
        }
        offset = end;
    }
    sink.events
}

#[test]
fn pseudo_random_streams_never_panic_and_ignore_chunking() {
    let mut rng = Lcg(0x9E37_79B9_7F4A_7C15);
    let limits = [ParserLimits::default(), tight_limits()];
    for iteration in 0..3_000_u32 {
        let length = (rng.pick(96)).saturating_add(1);
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            bytes.push(rng.byte());
        }
        for &limit in &limits {
            let whole = run_unchunked(limit, &bytes);
            let bytewise = run_bytewise(limit, &bytes);
            assert_eq!(whole, bytewise, "iteration {iteration}");
            let chunked = feed_random_chunks(limit, &bytes, &mut rng);
            assert_eq!(whole, chunked, "iteration {iteration}");
            for size in [2, 3, 5] {
                let fixed = run_chunks(limit, &bytes, size);
                assert_eq!(whole, fixed, "iteration {iteration} size {size}");
            }
        }
    }
}
