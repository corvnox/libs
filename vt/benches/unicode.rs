// SPDX-License-Identifier: GPL-3.0-or-later

use std::hint::black_box;
use std::time::Instant;

use corvnox_text::{Utf8Decoder, Utf8Step, char_width};

fn main() {
    let text = "ASCII text, \u{e9}\u{20ac}\u{1f600} CJK \u{4f60}\u{597d} combining e\u{301} ZWJ \u{1f469}\u{200d}\u{1f4bb}\n".repeat(4_096);
    let bytes = text.as_bytes();
    let runs = 20;
    let start = Instant::now();
    let mut decoded = 0_u64;
    for _ in 0..runs {
        let mut decoder = Utf8Decoder::new();
        for &byte in bytes {
            if let Utf8Step::Char(ch) = decoder.feed(byte) {
                decoded += u64::from(black_box(char_width(ch)) > 0);
            }
        }
    }
    let elapsed = start.elapsed();
    let total = bytes.len() * runs;
    black_box(decoded);
    println!(
        "vt_unicode: {total} bytes, {:.2} ms, {:.2} MiB/s",
        elapsed.as_secs_f64() * 1000.0,
        total as f64 / (1024.0 * 1024.0) / elapsed.as_secs_f64()
    );
}
