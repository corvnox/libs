// SPDX-License-Identifier: GPL-3.0-or-later

//! Streaming VT parser state machine and its responsibility modules.

mod control;
mod csi;
#[allow(clippy::module_inception)]
mod parser;
mod state;
mod strings;

pub use parser::Parser;
