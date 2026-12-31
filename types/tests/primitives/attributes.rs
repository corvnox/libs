// SPDX-License-Identifier: GPL-3.0-or-later

//! Attribute and modifier flag tests.

use corvnox_types::{AttrFlags, Attrs, ColorSpec, Modifiers, Rgb8, UnderlineStyle};

#[test]
fn attr_flags_bits_and_truncation() {
    let mut flags = AttrFlags::empty();
    assert!(flags.bits() == 0);
    assert!(!flags.contains(AttrFlags::BOLD));

    flags.insert(AttrFlags::BOLD);
    flags.insert(AttrFlags::ITALIC);
    let bold_italic =
        AttrFlags::from_bits_truncate(AttrFlags::BOLD.bits() | AttrFlags::ITALIC.bits());
    let bold_blink =
        AttrFlags::from_bits_truncate(AttrFlags::BOLD.bits() | AttrFlags::BLINK.bits());
    assert!(flags.contains(AttrFlags::BOLD));
    assert!(flags.contains(bold_italic));
    assert!(!flags.contains(bold_blink));
    assert_eq!(flags.bits(), 0x0005);

    flags.remove(AttrFlags::BOLD);
    assert!(!flags.contains(AttrFlags::BOLD));
    assert!(flags.contains(AttrFlags::ITALIC));

    assert_eq!(AttrFlags::from_bits_truncate(0xFFFF).bits(), 0x00FF);
    assert_eq!(AttrFlags::from_bits_truncate(0xFF01).bits(), 0x0001);
    assert_eq!(AttrFlags::default(), AttrFlags::empty());
}

#[test]
fn attrs_defaults_and_underline_styles() {
    let attrs = Attrs::default();
    assert_eq!(attrs.fg, ColorSpec::Default);
    assert_eq!(attrs.bg, ColorSpec::Default);
    assert_eq!(attrs.flags, AttrFlags::empty());
    assert_eq!(attrs.underline, UnderlineStyle::None);
    assert_eq!(attrs.underline_color, None);

    let styled = Attrs {
        fg: ColorSpec::Indexed(2),
        bg: ColorSpec::Rgb(Rgb8::new(1, 2, 3)),
        flags: AttrFlags::BOLD,
        underline: UnderlineStyle::Curly,
        underline_color: Some(ColorSpec::Indexed(4)),
    };
    assert_ne!(styled, attrs);
    assert_eq!(styled, styled);
}

#[test]
fn modifiers_bitflags() {
    let mut mods = Modifiers::empty();
    mods.insert(Modifiers::SHIFT);
    mods.insert(Modifiers::CTRL);
    let shift_ctrl =
        Modifiers::from_bits_truncate(Modifiers::SHIFT.bits() | Modifiers::CTRL.bits());
    assert!(mods.contains(Modifiers::SHIFT));
    assert!(mods.contains(shift_ctrl));
    assert!(!mods.contains(Modifiers::ALT));
    assert_eq!(mods.bits(), 0b0000_0101);

    mods.remove(Modifiers::SHIFT);
    assert!(!mods.contains(Modifiers::SHIFT));
    assert_eq!(mods.bits(), 0b0000_0100);

    assert_eq!(Modifiers::from_bits_truncate(0x81).bits(), 0x81);
    assert_eq!(Modifiers::default(), Modifiers::empty());
}
