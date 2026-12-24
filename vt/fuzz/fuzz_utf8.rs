// SPDX-License-Identifier: GPL-3.0-or-later

#![no_main]

use libfuzzer_sys::fuzz_target;

use corvnox_text::{Utf8Decoder, Utf8Step};

fuzz_target!(|data: &[u8]| {
    let mut decoder = Utf8Decoder::new();
    let mut decoded = 0_u64;
    for &byte in data {
        match decoder.feed(byte) {
            Utf8Step::Char(_) => decoded += 1,
            Utf8Step::Pending | Utf8Step::Invalid => {}
        }
    }
    let _ = decoded;
});
