// SPDX-License-Identifier: GPL-3.0-or-later

//! Geometry and color primitive tests.

use corvnox_types::{CellPos, CellSize, ColorSpec, PixelRect, Rgb8};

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
