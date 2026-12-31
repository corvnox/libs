// SPDX-License-Identifier: GPL-3.0-or-later

//! Builder state, limits and reset lifecycle.

use alloc::vec::Vec;

use crate::limits::ParserLimits;
use crate::params::Param;

pub(crate) struct ParamsBuilder {
    pub(super) entries: Vec<Param>,
    pub(super) current: Vec<u32>,
    pub(super) has_current: bool,
    pub(super) active: bool,
    pub(super) overflow: bool,
    pub(super) max_params: usize,
    pub(super) max_subparams: usize,
    pub(super) max_param_value: u32,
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
}
