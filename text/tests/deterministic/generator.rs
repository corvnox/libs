// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic alphabet, LCG generator and decoder driver.

use corvnox_text::{Utf8Decoder, Utf8Step};

pub(super) const ALPHABET: &[char] = &[
    'a',
    'Z',
    'é',
    '中',
    '👍',
    '💻',
    '❤',
    '\u{FE0F}',
    '\u{FE0E}',
    '\u{200D}',
    '\u{0301}',
    '\u{1F3FB}',
    '\u{1F3FD}',
    '\u{1F1E6}',
    '\u{1F1E7}',
    '\u{1F3F4}',
    '\u{E0067}',
    '\u{E007F}',
    '\u{20E3}',
    '\n',
];

pub(super) struct Lcg(pub(super) u64);

impl Lcg {
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }

    pub(super) fn index(&mut self, len: usize) -> usize {
        let len = u64::try_from(len).unwrap_or(u64::MAX);
        usize::try_from(self.next() % len).unwrap_or(0)
    }
}

pub(super) fn decode(bytes: &[u8], split: usize) -> (String, Vec<Utf8Step>, bool) {
    let mut decoder = Utf8Decoder::new();
    let mut chars = String::new();
    let mut steps = Vec::new();
    for part in [&bytes[..split], &bytes[split..]] {
        for &byte in part {
            let step = decoder.feed(byte);
            steps.push(step);
            if let Utf8Step::Char(ch) = step {
                chars.push(ch);
            }
        }
    }
    (chars, steps, decoder.is_pending())
}
