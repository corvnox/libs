// SPDX-License-Identifier: GPL-3.0-or-later

//! Semantic parser events observed by the recording sink.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Print(char),
    Execute(u8),
    Csi {
        params: Vec<Vec<u32>>,
        intermediates: Vec<u8>,
        private: Option<u8>,
        final_byte: u8,
    },
    Esc {
        intermediates: Vec<u8>,
        final_byte: u8,
    },
    Osc {
        number: u32,
        payload: Vec<u8>,
    },
    DcsHook {
        params: Vec<Vec<u32>>,
        intermediates: Vec<u8>,
        private: Option<u8>,
        final_byte: u8,
    },
    DcsPut(u8),
    DcsUnhook,
    DcsAbort,
    ApcStart,
    ApcPut(u8),
    ApcEnd,
    ApcAbort,
}
