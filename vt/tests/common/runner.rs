// SPDX-License-Identifier: GPL-3.0-or-later

//! Runner helpers feeding bytes to a parser with a recording sink.

use corvnox_vt::{Parser, ParserLimits};

use super::event::Event;
use super::sink::RecordingSink;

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
