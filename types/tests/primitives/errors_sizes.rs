// SPDX-License-Identifier: GPL-3.0-or-later

//! Error display and memory-size budget tests.

use core::mem::size_of;

use corvnox_types::{
    AttrFlags, Attrs, CellPos, CellSize, ColorSpec, ErrorCode, Modifiers, PixelRect, ProtocolError,
    Rgb8, UnderlineStyle,
};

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
