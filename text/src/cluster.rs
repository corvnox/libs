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

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use corvnox_types::{ErrorCode, ProtocolError};

use crate::width::{char_width, is_emoji_modifier, is_regional_indicator, is_zero_width};

/// Upper bound on one cluster's UTF-8 byte length (bounded against malicious
/// combining/ZWJ floods; typical clusters are far smaller).
const MAX_CLUSTER_BYTES: usize = 64;

/// A single display cluster: its text plus the cell width it occupies.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Cluster {
    text: String,
    width: u8,
}

impl Cluster {
    /// Creates a cluster from a scalar value.
    ///
    /// A stand-alone zero-width scalar still occupies one cell.
    #[must_use]
    pub fn new(ch: char) -> Self {
        let mut text = String::new();
        text.push(ch);
        let width = char_width(ch);
        Self {
            text,
            width: if width == 0 { 1 } else { width },
        }
    }

    /// Returns the cluster's text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns the cell width of the cluster.
    #[must_use]
    pub fn width(&self) -> u8 {
        self.width
    }

    /// Tries to extend the cluster with `ch`, returning `true` on success.
    ///
    /// On rejection the cluster is left unchanged.
    pub fn try_push(&mut self, ch: char) -> bool {
        if self.text.len().saturating_add(ch.len_utf8()) > MAX_CLUSTER_BYTES {
            return false;
        }
        if is_zero_width(ch) {
            self.text.push(ch);
            if ch == '\u{FE0F}' && self.width == 1 {
                self.width = 2;
            }
            return true;
        }

        if self.ends_with_zwj() {
            self.text.push(ch);
            if char_width(ch) == 2 && self.width < 2 {
                self.width = 2;
            }
            return true;
        }

        if self.is_single_regional_indicator() && is_regional_indicator(ch) {
            self.text.push(ch);
            self.width = 2;
            return true;
        }

        if is_emoji_modifier(ch) && self.has_emoji_modifier_base() {
            self.text.push(ch);
            self.width = 2;
            return true;
        }

        false
    }

    fn ends_with_zwj(&self) -> bool {
        self.text.ends_with('\u{200D}')
    }

    fn is_single_regional_indicator(&self) -> bool {
        let mut chars = self.text.chars();
        match (chars.next(), chars.next()) {
            (Some(ch), None) => is_regional_indicator(ch),
            _ => false,
        }
    }

    fn has_emoji_modifier_base(&self) -> bool {
        let mut chars = self.text.chars().rev();
        let Some(last) = chars.next() else {
            return false;
        };
        let base = if last == '\u{FE0F}' {
            let Some(previous) = chars.next() else {
                return false;
            };
            previous
        } else {
            last
        };
        is_emoji_modifier_base(base)
    }
}

fn is_emoji_modifier_base(ch: char) -> bool {
    !is_emoji_modifier(ch)
        && !is_regional_indicator(ch)
        && matches!(ch as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF)
}

/// An intern table that assigns stable `u32` identifiers to clusters.
#[derive(Clone, Debug, Default)]
pub struct ClusterTable {
    clusters: Vec<Cluster>,
    index: BTreeMap<String, u32>,
}

impl ClusterTable {
    /// Creates an empty cluster table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Interns a cluster, returning an existing id when its text is known.
    ///
    /// Returns [`ErrorCode::LimitExceeded`] if the `u32` id space is exhausted.
    pub fn try_intern(&mut self, cluster: Cluster) -> corvnox_types::Result<u32> {
        if let Some(&id) = self.index.get(cluster.text()) {
            return Ok(id);
        }
        let id = u32::try_from(self.clusters.len()).map_err(|_| {
            ProtocolError::new(ErrorCode::LimitExceeded, "cluster id space exhausted")
        })?;
        let key = String::from(cluster.text());
        self.index.insert(key, id);
        self.clusters.push(cluster);
        Ok(id)
    }

    /// Interns a cluster, returning an existing id when its text is known.
    pub fn intern(&mut self, cluster: Cluster) -> u32 {
        self.try_intern(cluster).unwrap_or(u32::MAX)
    }

    /// Returns the cluster for `id`, if it exists.
    #[must_use]
    pub fn get(&self, id: u32) -> Option<&Cluster> {
        let index = usize::try_from(id).ok()?;
        self.clusters.get(index)
    }

    /// Returns the number of interned clusters.
    #[must_use]
    pub fn len(&self) -> usize {
        self.clusters.len()
    }

    /// Returns `true` when the table has no clusters.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.clusters.is_empty()
    }
}
