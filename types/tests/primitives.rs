// SPDX-License-Identifier: GPL-3.0-or-later

use core::mem::size_of;

use corvnox_types::{
    AttrFlags, Attrs, CellPos, CellSize, ColorSpec, ErrorCode, Modifiers, PixelRect, ProtocolError,
    Rgb8, UnderlineStyle,
};

#[test]
fn geometry_constructors_and_defaults() {
    let pos = CellPos::new(3, 7);
    assert_eq!((pos.row, pos.col), (3, 7));
    assert_eq!(CellPos::default(), CellPos::new(0, 0));

    let size = CellSize::new(24, 80);
    assert_eq!((size.rows, size.cols), (24, 80));
    assert_eq!(CellSize::default(), CellSize::new(0, 0));

    let rect = PixelRect::new(1, 2, 300, 400);
    assert_eq!((rect.x, rect.y, rect.width, rect.height), (1, 2, 300, 400));
    assert_eq!(PixelRect::default(), PixelRect::new(0, 0, 0, 0));
}

#[test]
fn color_defaults_and_construction() {
    let rgb = Rgb8::new(0x12, 0x34, 0x56);
    assert_eq!((rgb.r, rgb.g, rgb.b), (0x12, 0x34, 0x56));
    assert_eq!(Rgb8::default(), Rgb8::new(0, 0, 0));

    assert_eq!(ColorSpec::default(), ColorSpec::Default);
    assert_ne!(ColorSpec::Default, ColorSpec::Indexed(0));
    assert_eq!(
        ColorSpec::Rgb(rgb),
        ColorSpec::Rgb(Rgb8::new(0x12, 0x34, 0x56))
    );
}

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

#[test]
fn error_display_and_values() {
    let err = ProtocolError::new(ErrorCode::InvalidSequence, "bad lead byte");
    assert_eq!(err.code, ErrorCode::InvalidSequence);
    assert_eq!(err.detail, "bad lead byte");
    assert_eq!(err.to_string(), "invalid sequence: bad lead byte");

    let err = ProtocolError::new(ErrorCode::PayloadTooLarge, "osc cap");
    assert_eq!(err.to_string(), "payload too large: osc cap");
    let err = ProtocolError::new(ErrorCode::LimitExceeded, "params");
    assert_eq!(err.to_string(), "limit exceeded: params");
    let err = ProtocolError::new(ErrorCode::Unsupported, "mode");
    assert_eq!(err.to_string(), "unsupported: mode");
}

#[test]
fn primitive_size_budgets() {
    assert_eq!(size_of::<CellPos>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<CellSize>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<PixelRect>(), 16);
    assert_eq!(size_of::<Rgb8>(), 3);
    assert_eq!(size_of::<Modifiers>(), 1);
    assert_eq!(size_of::<AttrFlags>(), 2);
    assert_eq!(size_of::<UnderlineStyle>(), 1);
    assert_eq!(size_of::<ErrorCode>(), 1);
    assert!(size_of::<ColorSpec>() <= 8);
    assert!(size_of::<Attrs>() <= 24);
    assert!(size_of::<ProtocolError>() <= 32);
}
