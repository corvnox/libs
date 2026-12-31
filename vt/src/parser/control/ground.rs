// SPDX-License-Identifier: GPL-3.0-or-later

//! Ground-state text and control byte handling.

use corvnox_text::Utf8Step;

use crate::parser::parser::Parser;
use crate::parser::state::State;
use crate::perform::Perform;

impl Parser {
    pub(crate) fn ground_byte(&mut self, sink: &mut impl Perform, byte: u8) {
        if byte < 0x80 {
            if self.utf8.is_pending() {
                self.utf8.reset();
                sink.print('\u{FFFD}');
            }
            match byte {
                0x1B => {
                    self.reset_sequence();
                    self.state = State::Escape;
                }
                0x00..=0x1F => sink.execute(byte),
                0x7F => {}
                _ => sink.print(char::from(byte)),
            }
            return;
        }
        match self.utf8.feed(byte) {
            Utf8Step::Pending => {}
            Utf8Step::Char(ch) => sink.print(ch),
            Utf8Step::Invalid => sink.print('\u{FFFD}'),
        }
    }
}
