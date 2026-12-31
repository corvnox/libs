// SPDX-License-Identifier: GPL-3.0-or-later

//! Parameter finalization and current-entry management.

use crate::params::{Param, Params};

use super::state::ParamsBuilder;

impl ParamsBuilder {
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

    pub(super) fn start_param(&mut self) {
        if self.entries.len() >= self.max_params {
            self.overflow = true;
            return;
        }
        self.current.clear();
        self.current.push(0);
        self.has_current = true;
        self.active = true;
    }

    pub(super) fn push_current(&mut self) {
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
