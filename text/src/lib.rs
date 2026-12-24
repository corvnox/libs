// SPDX-License-Identifier: GPL-3.0-or-later

//! Text policy primitives for Corvnox Terminal: incremental UTF-8 decoding,
//! cell width classification, and cluster interning.
//!
//! The crate is `no_std` with `alloc`, forbids `unsafe`, and has no
//! third-party dependencies.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod cluster;
mod tables;
pub mod utf8;
pub mod width;

pub use cluster::{Cluster, ClusterTable};
pub use utf8::{Utf8Decoder, Utf8Step};
pub use width::{char_width, is_emoji_modifier, is_regional_indicator, is_zero_width};
