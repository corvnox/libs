// SPDX-License-Identifier: GPL-3.0-or-later

//! CSI event constructor for tests.

use crate::common::event::Event;

pub(super) fn csi(
    params: Vec<Vec<u32>>,
    intermediates: Vec<u8>,
    private: Option<u8>,
    final_byte: u8,
) -> Event {
    Event::Csi {
        params,
        intermediates,
        private,
        final_byte,
    }
}
