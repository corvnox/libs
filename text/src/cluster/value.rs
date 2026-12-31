// SPDX-License-Identifier: GPL-3.0-or-later

//! Cluster value, construction and accessors.

use alloc::string::String;

use crate::width::char_width;

/// A single display cluster: its text plus the cell width it occupies.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Cluster {
    pub(super) text: String,
    pub(super) width: u8,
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
}
