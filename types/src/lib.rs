// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared primitive data types for Corvnox Terminal.
//!
//! The crate holds plain data and small pure helpers only: no I/O, OS, policy,
//! rendering, parsing, clocks, or third-party dependencies. It is `no_std`
//! with no allocator.

#![no_std]
#![forbid(unsafe_code)]

pub mod attrs;
pub mod color;
pub mod error;
pub mod geometry;
pub mod input;

pub use attrs::{AttrFlags, Attrs, UnderlineStyle};
pub use color::{ColorSpec, Rgb8};
pub use error::{ErrorCode, ProtocolError, Result};
pub use geometry::{CellPos, CellSize, PixelRect};
pub use input::Modifiers;
