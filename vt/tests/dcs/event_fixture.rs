// SPDX-License-Identifier: GPL-3.0-or-later

//! DCS hook event constructor for tests.

use crate::common::event::Event;

pub(super) fn dcs_hook(
    params: Vec<Vec<u32>>,
    intermediates: Vec<u8>,
    private: Option<u8>,
    final_byte: u8,
) -> Event {
    Event::DcsHook {
        params,
        intermediates,
        private,
        final_byte,
    }
}
