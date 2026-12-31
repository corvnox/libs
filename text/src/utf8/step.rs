// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoder output step for one fed byte.

/// The result of feeding one byte to a [`crate::utf8::Utf8Decoder`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Utf8Step {
    /// A valid but incomplete multibyte sequence is buffered.
    Pending,
    /// A complete scalar value was decoded.
    Char(char),
    /// The input is not a valid UTF-8 sequence; the decoder was reset.
    Invalid,
}
