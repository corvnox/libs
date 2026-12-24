// SPDX-License-Identifier: GPL-3.0-or-later

//! Streaming VT parser primitives for Corvnox Terminal.
//!
//! The crate provides a bounded, chunk-independent state machine that turns
//! terminal byte streams into semantic callback events. It holds no screen
//! state, performs no I/O, forbids `unsafe`, and depends only on
//! `corvnox-text` for incremental UTF-8 decoding.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod limits;
pub mod params;
pub mod parser;
pub mod perform;

pub use limits::ParserLimits;
pub use params::{Param, Params};
pub use parser::Parser;
pub use perform::Perform;
