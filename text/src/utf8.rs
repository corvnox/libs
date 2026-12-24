// SPDX-License-Identifier: GPL-3.0-or-later

//! Incremental UTF-8 decoding across arbitrary input chunks.
//!
//! One byte is fed per call. ASCII bytes complete immediately; multibyte
//! sequences are buffered until complete, validated with
//! `core::str::from_utf8`, and decoded without losing bytes across calls.

/// The result of feeding one byte to a [`Utf8Decoder`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Utf8Step {
    /// A valid but incomplete multibyte sequence is buffered.
    Pending,
    /// A complete scalar value was decoded.
    Char(char),
    /// The input is not a valid UTF-8 sequence; the decoder was reset.
    Invalid,
}

/// An incremental byte-at-a-time UTF-8 decoder.
#[derive(Clone, Copy, Debug)]
pub struct Utf8Decoder {
    bytes: [u8; 4],
    len: usize,
}

impl Default for Utf8Decoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Utf8Decoder {
    /// Creates an empty decoder.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bytes: [0; 4],
            len: 0,
        }
    }

    /// Returns `true` when a partial multibyte sequence is buffered.
    #[must_use]
    pub const fn is_pending(&self) -> bool {
        self.len != 0
    }

    /// Discards any buffered partial sequence.
    pub fn reset(&mut self) {
        self.len = 0;
    }

    /// Feeds one input byte, returning the decoding step it produces.
    pub fn feed(&mut self, byte: u8) -> Utf8Step {
        if self.len == 0 {
            if byte < 0x80 {
                return Utf8Step::Char(byte as char);
            }
            if expected_len(byte) == 0 {
                return Utf8Step::Invalid;
            }
            let Some(slot) = self.bytes.get_mut(0) else {
                return Utf8Step::Invalid;
            };
            *slot = byte;
            self.len = 1;
            return Utf8Step::Pending;
        }

        if byte & 0xC0 != 0x80 {
            self.reset();
            return Utf8Step::Invalid;
        }

        let Some(&lead) = self.bytes.first() else {
            self.reset();
            return Utf8Step::Invalid;
        };
        let expected = expected_len(lead);
        if expected == 0 || self.len >= expected {
            self.reset();
            return Utf8Step::Invalid;
        }

        let Some(slot) = self.bytes.get_mut(self.len) else {
            self.reset();
            return Utf8Step::Invalid;
        };
        *slot = byte;
        self.len += 1;
        if self.len < expected {
            return Utf8Step::Pending;
        }

        let step = complete(&self.bytes, expected);
        self.reset();
        step
    }
}

fn expected_len(lead: u8) -> usize {
    match lead {
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => 0,
    }
}

fn complete(bytes: &[u8; 4], expected: usize) -> Utf8Step {
    let Some(slice) = bytes.get(..expected) else {
        return Utf8Step::Invalid;
    };
    match core::str::from_utf8(slice) {
        Ok(text) => text
            .chars()
            .next()
            .map_or(Utf8Step::Invalid, Utf8Step::Char),
        Err(_) => Utf8Step::Invalid,
    }
}
