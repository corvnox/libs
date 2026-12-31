// SPDX-License-Identifier: GPL-3.0-or-later

//! Sequence length validation and UTF-8 completion checks.

use super::step::Utf8Step;

pub(super) fn expected_len(lead: u8) -> usize {
    match lead {
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => 0,
    }
}

pub(super) fn complete(bytes: &[u8; 4], expected: usize) -> Utf8Step {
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
