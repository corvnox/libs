// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared decoder step fixture constants.

use corvnox_text::Utf8Step;

pub(super) const PENDING: Utf8Step = Utf8Step::Pending;
pub(super) const INVALID: Utf8Step = Utf8Step::Invalid;
