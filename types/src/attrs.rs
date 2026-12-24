// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell attribute flags, underline styles, and resolved cell attributes.

use crate::color::ColorSpec;

/// A set of cell display attribute flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AttrFlags(u16);

impl AttrFlags {
    /// Bold text.
    pub const BOLD: Self = Self(1 << 0);
    /// Dim or faint text.
    pub const DIM: Self = Self(1 << 1);
    /// Italic text.
    pub const ITALIC: Self = Self(1 << 2);
    /// Blinking text.
    pub const BLINK: Self = Self(1 << 3);
    /// Reverse video.
    pub const REVERSE: Self = Self(1 << 4);
    /// Hidden or invisible text.
    pub const HIDDEN: Self = Self(1 << 5);
    /// Strikethrough text.
    pub const STRIKETHROUGH: Self = Self(1 << 6);
    /// Overlined text.
    pub const OVERLINE: Self = Self(1 << 7);

    const ALL: u16 = 0x00FF;

    /// Returns the empty flag set.
    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Inserts all flags from `other`.
    pub const fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    /// Removes all flags from `other`.
    pub const fn remove(&mut self, other: Self) {
        self.0 &= !other.0;
    }

    /// Returns `true` when all flags from `other` are present.
    #[must_use]
    pub const fn contains(&self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Returns the raw flag bits.
    #[must_use]
    pub const fn bits(&self) -> u16 {
        self.0
    }

    /// Returns the flags with undefined bits discarded.
    #[must_use]
    pub const fn from_bits_truncate(bits: u16) -> Self {
        Self(bits & Self::ALL)
    }
}

/// The underline decoration style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum UnderlineStyle {
    /// No underline.
    #[default]
    None,
    /// A single underline.
    Single,
    /// A double underline.
    Double,
    /// A curly underline.
    Curly,
    /// A dotted underline.
    Dotted,
    /// A dashed underline.
    Dashed,
}

/// Resolved visual attributes for a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Attrs {
    /// Foreground color.
    pub fg: ColorSpec,
    /// Background color.
    pub bg: ColorSpec,
    /// Display attribute flags.
    pub flags: AttrFlags,
    /// Underline style.
    pub underline: UnderlineStyle,
    /// Optional underline color override.
    pub underline_color: Option<ColorSpec>,
}
