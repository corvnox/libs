// SPDX-License-Identifier: GPL-3.0-or-later

//! UTF-8 decoder invariance across split points.

use crate::generator::{ALPHABET, Lcg, decode};

#[test]
fn utf8_decoder_is_invariant_across_every_split() {
    let mut rng = Lcg(0x1234_5678_9ABC_DEF0);
    for _ in 0..24 {
        let len = 1 + rng.index(24);
        let mut text = String::new();
        for _ in 0..len {
            text.push(ALPHABET[rng.index(ALPHABET.len())]);
        }
        let bytes = text.as_bytes();
        let baseline = decode(bytes, 0);
        assert_eq!(baseline.0, text);
        for split in 0..=bytes.len() {
            assert_eq!(decode(bytes, split), baseline);
        }
    }

    for _ in 0..32 {
        let len = rng.index(16);
        let mut bytes = Vec::with_capacity(len);
        for _ in 0..len {
            bytes.push(u8::try_from(rng.next() & 0xFF).unwrap_or(0));
        }
        let baseline = decode(&bytes, 0);
        for split in 0..=bytes.len() {
            assert_eq!(decode(&bytes, split), baseline);
        }
    }
}
