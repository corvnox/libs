// SPDX-License-Identifier: GPL-3.0-or-later

//! Sorted, non-overlapping code point ranges for width classification.
//!
//! A pinned Unicode data snapshot keeps the tables deterministic. Ranges are
//! sorted by start and must never overlap; the unit test enforces both
//! invariants.

#[cfg(test)]
mod tests;
mod wide;
mod zero_width;

pub(crate) use wide::WIDE_RANGES;
pub(crate) use zero_width::ZERO_WIDTH_RANGES;
