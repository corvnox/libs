// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_text::{Cluster, Utf8Decoder, Utf8Step};

const ALPHABET: &[char] = &[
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

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }

    fn index(&mut self, len: usize) -> usize {
        let len = u64::try_from(len).unwrap_or(u64::MAX);
        usize::try_from(self.next() % len).unwrap_or(0)
    }
}

fn decode(bytes: &[u8], split: usize) -> (String, Vec<Utf8Step>, bool) {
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

#[test]
fn cluster_pushes_stay_bounded_and_rejections_are_inert() {
    let mut rng = Lcg(0xF00D_CAFE_1234_5678);
    for _ in 0..48 {
        let start = ALPHABET[rng.index(ALPHABET.len())];
        let mut cluster = Cluster::new(start);
        assert_eq!(cluster.text().chars().count(), 1);
        assert!(cluster.text().len() <= 64);
        assert!((1..=2).contains(&cluster.width()));

        let mut pushes = 1 + rng.index(80);
        while pushes > 0 {
            pushes -= 1;
            let ch = ALPHABET[rng.index(ALPHABET.len())];
            let before_text = String::from(cluster.text());
            let before_width = cluster.width();
            let before_len = cluster.text().len();
            if cluster.try_push(ch) {
                assert_eq!(cluster.text().len(), before_len + ch.len_utf8());
                assert!(cluster.text().len() <= 64);
                assert!((1..=2).contains(&cluster.width()));
                assert!(cluster.width() >= before_width);
            } else {
                assert_eq!(cluster.text(), before_text);
                assert_eq!(cluster.width(), before_width);
                assert_eq!(cluster.text().len(), before_len);
            }
        }
    }
}
