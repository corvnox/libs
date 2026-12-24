// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded parameter storage and the incremental parameter builder.

use alloc::vec::Vec;

use crate::limits::ParserLimits;

/// One parameter entry: a primary value followed by optional subparameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Param {
    /// Primary value at index zero, followed by subparameter values.
    pub values: Vec<u32>,
}

/// A bounded list of parsed control-sequence parameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Params {
    entries: Vec<Param>,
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

pub(crate) struct ParamsBuilder {
    entries: Vec<Param>,
    current: Vec<u32>,
    has_current: bool,
    active: bool,
    overflow: bool,
    max_params: usize,
    max_subparams: usize,
    max_param_value: u32,
}

impl ParamsBuilder {
    pub(crate) fn new(limits: ParserLimits) -> Self {
        Self {
            entries: Vec::new(),
            current: Vec::new(),
            has_current: false,
            active: false,
            overflow: false,
            max_params: limits.max_params,
            max_subparams: limits.max_subparams,
            max_param_value: limits.max_param_value,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.entries.clear();
        self.current.clear();
        self.has_current = false;
        self.active = false;
        self.overflow = false;
    }

    pub(crate) fn overflowed(&self) -> bool {
        self.overflow
    }

    pub(crate) fn digit(&mut self, digit: u8) {
        if self.overflow {
            return;
        }
        if !self.has_current {
            self.start_param();
        }
        if self.overflow {
            return;
        }
        let Some(value) = self.current.last_mut() else {
            return;
        };
        let digit = u32::from(digit);
        *value = value
            .saturating_mul(10)
            .saturating_add(digit)
            .min(self.max_param_value);
    }

    pub(crate) fn semicolon(&mut self) {
        if self.overflow {
            return;
        }
        self.active = true;
        if !self.has_current {
            self.start_param();
        }
        if self.overflow {
            return;
        }
        self.push_current();
    }

    pub(crate) fn colon(&mut self) {
        if self.overflow {
            return;
        }
        self.active = true;
        if !self.has_current {
            self.start_param();
        }
        if self.overflow {
            return;
        }
        if self.current.len() > self.max_subparams {
            self.overflow = true;
            return;
        }
        self.current.push(0);
    }

    pub(crate) fn finish(&mut self) -> Params {
        if self.overflow {
            return Params::default();
        }
        if self.has_current {
            self.push_current();
        } else if self.active {
            if self.entries.len() >= self.max_params {
                self.overflow = true;
                return Params::default();
            }
            self.entries.push(Param {
                values: alloc::vec![0],
            });
        }
        if self.overflow {
            return Params::default();
        }
        self.active = false;
        self.current.clear();
        self.has_current = false;
        Params {
            entries: core::mem::take(&mut self.entries),
        }
    }

    fn start_param(&mut self) {
        if self.entries.len() >= self.max_params {
            self.overflow = true;
            return;
        }
        self.current.clear();
        self.current.push(0);
        self.has_current = true;
        self.active = true;
    }

    fn push_current(&mut self) {
        if !self.has_current {
            return;
        }
        if self.entries.len() >= self.max_params {
            self.overflow = true;
            self.current.clear();
            self.has_current = false;
            return;
        }
        let values = core::mem::take(&mut self.current);
        self.entries.push(Param { values });
        self.has_current = false;
    }
}
