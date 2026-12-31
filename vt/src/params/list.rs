// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsed parameter list and accessors.

use alloc::vec::Vec;

use super::param::Param;

/// A bounded list of parsed control-sequence parameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Params {
    pub(super) entries: Vec<Param>,
}

impl Params {
    /// Returns the number of parameter entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when no parameters were parsed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the value slice for the parameter at `index`.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&[u32]> {
        self.entries.get(index).map(|param| param.values.as_slice())
    }

    /// Returns the primary value at `index`, or `default` when absent.
    #[must_use]
    pub fn value(&self, index: usize, default: u32) -> u32 {
        self.get(index)
            .and_then(|values| values.first())
            .copied()
            .unwrap_or(default)
    }

    /// Iterates over all parameter value slices in order.
    pub fn iter(&self) -> impl Iterator<Item = &[u32]> {
        self.entries.iter().map(|param| param.values.as_slice())
    }
}
