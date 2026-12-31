// SPDX-License-Identifier: GPL-3.0-or-later

//! Byte-at-a-time decoder state and feed logic.

use super::sequence::{complete, expected_len};
use super::step::Utf8Step;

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
