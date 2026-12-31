// SPDX-License-Identifier: GPL-3.0-or-later

//! Single parameter entry with primary value and subparameters.

use alloc::vec::Vec;

/// One parameter entry: a primary value followed by optional subparameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Param {
    /// Primary value at index zero, followed by subparameter values.
    pub values: Vec<u32>,
}
