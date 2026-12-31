// SPDX-License-Identifier: GPL-3.0-or-later

//! Grapheme-like cluster assembly and interning.
//!
//! The join policy is deliberately conservative and independent of a full
//! UAX #29 implementation:
//! - zero-width characters (combining marks, variation selectors, format
//!   characters, and ZWJ) always extend the current cluster;
//! - VS16 changes a width-1 cluster to width 2;
//! - any scalar following ZWJ extends the cluster, raising width to at least
//!   2 when that scalar is wide;
//! - emoji skin-tone modifiers extend an emoji-capable base (or that base plus
//!   VS16), keep width 2, and may not repeat directly;
//! - exactly two regional indicators form one width-2 cluster;
//! - anything else is rejected without modifying the cluster.

mod extension;
mod table;
mod value;

pub use table::ClusterTable;
pub use value::Cluster;
