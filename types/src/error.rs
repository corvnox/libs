// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed protocol error values shared across Corvnox layers.

use core::fmt;

/// A coarse classification for protocol errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// Input bytes are not a well-formed sequence.
    InvalidSequence,
    /// A payload exceeds the accepted size.
    PayloadTooLarge,
    /// A configured resource limit was reached.
    LimitExceeded,
    /// The requested operation or feature is not supported.
    Unsupported,
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::InvalidSequence => "invalid sequence",
            Self::PayloadTooLarge => "payload too large",
            Self::LimitExceeded => "limit exceeded",
            Self::Unsupported => "unsupported",
        };
        f.write_str(name)
    }
}

/// A protocol error value with a static detail message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProtocolError {
    /// The error classification.
    pub code: ErrorCode,
    /// A short static description of the failure.
    pub detail: &'static str,
}

impl ProtocolError {
    /// Creates a protocol error with the given code and detail message.
    #[must_use]
    pub const fn new(code: ErrorCode, detail: &'static str) -> Self {
        Self { code, detail }
    }
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl core::error::Error for ProtocolError {}

/// A result using [`ProtocolError`] as the error type.
pub type Result<T> = core::result::Result<T, ProtocolError>;
