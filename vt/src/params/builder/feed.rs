// SPDX-License-Identifier: GPL-3.0-or-later

//! Digit, semicolon and colon input handling.

use super::state::ParamsBuilder;

impl ParamsBuilder {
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
}
