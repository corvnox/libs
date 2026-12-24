// SPDX-License-Identifier: GPL-3.0-or-later

//! Modifier key bits shared by input events.

/// A set of modifier key flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers(u8);

impl Modifiers {
    /// Shift key.
    pub const SHIFT: Self = Self(1 << 0);
    /// Alt key.
    pub const ALT: Self = Self(1 << 1);
    /// Control key.
    pub const CTRL: Self = Self(1 << 2);
    /// Super or Windows key.
    pub const SUPER: Self = Self(1 << 3);
    /// Hyper key.
    pub const HYPER: Self = Self(1 << 4);
    /// Meta key.
    pub const META: Self = Self(1 << 5);
    /// Caps Lock state.
    pub const CAPS_LOCK: Self = Self(1 << 6);
    /// Num Lock state.
    pub const NUM_LOCK: Self = Self(1 << 7);

    const ALL: u8 = 0xFF;

    /// Returns the empty modifier set.
    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Inserts all modifiers from `other`.
    pub const fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    /// Removes all modifiers from `other`.
    pub const fn remove(&mut self, other: Self) {
        self.0 &= !other.0;
    }

    /// Returns `true` when all modifiers from `other` are present.
    #[must_use]
    pub const fn contains(&self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Returns the raw modifier bits.
    #[must_use]
    pub const fn bits(&self) -> u8 {
        self.0
    }

    /// Returns the modifiers with undefined bits discarded.
    #[must_use]
    pub const fn from_bits_truncate(bits: u8) -> Self {
        Self(bits & Self::ALL)
    }
}
