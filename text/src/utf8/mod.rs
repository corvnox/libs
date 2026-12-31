// SPDX-License-Identifier: GPL-3.0-or-later

//! Incremental UTF-8 decoding across arbitrary input chunks.
//!
//! One byte is fed per call. ASCII bytes complete immediately; multibyte
//! sequences are buffered until complete, validated with
//! `core::str::from_utf8`, and decoded without losing bytes across calls.

mod decoder;
mod sequence;
mod step;

pub use decoder::Utf8Decoder;
pub use step::Utf8Step;
