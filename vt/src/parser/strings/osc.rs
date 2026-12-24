// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC string buffering, termination and number/payload parsing.

use crate::perform::Perform;

use crate::parser::parser::Parser;
use crate::parser::state::State;

impl Parser {
    pub(crate) fn osc_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        match self.state {
            State::OscString => match byte {
                0x07 => self.finish_osc(sink),
                0x1B => self.state = State::OscEscape,
                0x18 | 0x1A => {
                    sink.execute(byte);
                    self.abort_osc();
                    self.reset_sequence();
                    self.state = State::Ground;
                }
                _ => self.osc_push(byte),
            },
            State::OscEscape => match byte {
                0x5C => self.finish_osc(sink),
                0x18 | 0x1A => {
                    sink.execute(byte);
                    self.abort_osc();
                    self.reset_sequence();
                    self.state = State::Ground;
                }
                _ => {
                    self.abort_osc();
                    self.reset_sequence();
                    self.state = State::Escape;
                    self.escape_byte(sink, byte);
                }
            },
            _ => {}
        }
    }

    fn osc_push(&mut self, byte: u8) {
        if self.osc_overflow {
            return;
        }
        if self.osc_buf.len() >= self.limits.max_osc_bytes {
            self.osc_overflow = true;
            self.osc_buf.clear();
            return;
        }
        self.osc_buf.push(byte);
    }

    fn abort_osc(&mut self) {
        self.osc_buf.clear();
        self.osc_overflow = false;
    }

    fn finish_osc(&mut self, sink: &mut impl Perform) {
        if !self.osc_overflow
            && let Some((number, payload)) = parse_osc(&self.osc_buf)
        {
            sink.osc_dispatch(number, payload);
        }
        self.abort_osc();
        self.reset_sequence();
        self.state = State::Ground;
    }
}

fn parse_osc(buffer: &[u8]) -> Option<(u32, &[u8])> {
    let (digits, payload) = match buffer.iter().position(|&byte| byte == b';') {
        Some(semicolon) => (
            buffer.get(..semicolon)?,
            buffer.get(semicolon.saturating_add(1)..)?,
        ),
        None => (buffer, &[][..]),
    };
    if digits.is_empty() {
        return None;
    }
    let mut number = 0_u32;
    for &byte in digits {
        if !byte.is_ascii_digit() {
            return None;
        }
        number = number
            .saturating_mul(10)
            .saturating_add(u32::from(byte - b'0'));
    }
    Some((number, payload))
}
