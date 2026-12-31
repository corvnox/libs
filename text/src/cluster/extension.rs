// SPDX-License-Identifier: GPL-3.0-or-later

//! Cluster extension policy and scalar classification.

use crate::width::{char_width, is_emoji_modifier, is_regional_indicator, is_zero_width};

use super::value::Cluster;

/// Upper bound on one cluster's UTF-8 byte length (bounded against malicious
/// combining/ZWJ floods; typical clusters are far smaller).
const MAX_CLUSTER_BYTES: usize = 64;

impl Cluster {
    /// Tries to extend the cluster with `ch`, returning `true` on success.
    ///
    /// On rejection the cluster is left unchanged.
    pub fn try_push(&mut self, ch: char) -> bool {
        if self.text.len().saturating_add(ch.len_utf8()) > MAX_CLUSTER_BYTES {
            return false;
        }
        if is_zero_width(ch) {
            self.text.push(ch);
            if ch == '\u{FE0F}' && self.width == 1 {
                self.width = 2;
            }
            return true;
        }

        if self.ends_with_zwj() {
            self.text.push(ch);
            if char_width(ch) == 2 && self.width < 2 {
                self.width = 2;
            }
            return true;
        }

        if self.is_single_regional_indicator() && is_regional_indicator(ch) {
            self.text.push(ch);
            self.width = 2;
            return true;
        }

        if is_emoji_modifier(ch) && self.has_emoji_modifier_base() {
            self.text.push(ch);
            self.width = 2;
            return true;
        }

        false
    }

    fn ends_with_zwj(&self) -> bool {
        self.text.ends_with('\u{200D}')
    }

    fn is_single_regional_indicator(&self) -> bool {
        let mut chars = self.text.chars();
        match (chars.next(), chars.next()) {
            (Some(ch), None) => is_regional_indicator(ch),
            _ => false,
        }
    }

    fn has_emoji_modifier_base(&self) -> bool {
        let mut chars = self.text.chars().rev();
        let Some(last) = chars.next() else {
            return false;
        };
        let base = if last == '\u{FE0F}' {
            let Some(previous) = chars.next() else {
                return false;
            };
            previous
        } else {
            last
        };
        is_emoji_modifier_base(base)
    }
}

fn is_emoji_modifier_base(ch: char) -> bool {
    !is_emoji_modifier(ch)
        && !is_regional_indicator(ch)
        && matches!(ch as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF)
}
