// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal color specifications.

/// An 8-bit-per-channel RGB color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rgb8 {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Rgb8 {
    /// Creates an RGB color from its three channels.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// An unresolved color specification.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorSpec {
    /// The terminal's default foreground or background.
    #[default]
    Default,
    /// A palette index.
    Indexed(u8),
    /// A direct RGB color.
    Rgb(Rgb8),
}
