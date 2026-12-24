# Uso de corvnox-types

```toml
[dependencies]
corvnox-types = { path = "../libs/types" }
```

## Geometría

```rust
use corvnox_types::{CellPos, CellSize, PixelRect};
let pos = CellPos::new(3, 7);
assert_eq!((pos.row, pos.col), (3, 7));
assert_eq!(CellPos::default(), CellPos::new(0, 0));
let size = CellSize::new(24, 80);
assert_eq!((size.rows, size.cols), (24, 80));
let rect = PixelRect::new(1, 2, 300, 400);
assert_eq!((rect.x, rect.y, rect.width, rect.height), (1, 2, 300, 400));
```

## Colores y atributos

```rust
use corvnox_types::{AttrFlags, Attrs, ColorSpec, Rgb8, UnderlineStyle};
let rgb = Rgb8::new(0x12, 0x34, 0x56);
assert_eq!((rgb.r, rgb.g, rgb.b), (0x12, 0x34, 0x56));
assert_eq!(ColorSpec::default(), ColorSpec::Default);
let mut flags = AttrFlags::empty();
flags.insert(AttrFlags::BOLD);
flags.insert(AttrFlags::ITALIC);
assert!(flags.contains(AttrFlags::BOLD));
assert_eq!(flags.bits(), 0x0005);
assert_eq!(AttrFlags::from_bits_truncate(0xFFFF).bits(), 0x00FF);
flags.remove(AttrFlags::BOLD);
assert!(!flags.contains(AttrFlags::BOLD));
let attrs = Attrs {
    fg: ColorSpec::Indexed(2),
    bg: ColorSpec::Rgb(Rgb8::new(1, 2, 3)),
    flags,
    underline: UnderlineStyle::Curly,
    underline_color: Some(ColorSpec::Indexed(4)),
};
assert_eq!(attrs.underline, UnderlineStyle::Curly);
assert_eq!(Attrs::default().underline, UnderlineStyle::None);
```

## Modificadores de entrada

```rust
use corvnox_types::Modifiers;
let mut mods = Modifiers::empty();
mods.insert(Modifiers::SHIFT);
mods.insert(Modifiers::CTRL);
assert!(mods.contains(Modifiers::SHIFT));
assert_eq!(mods.bits(), 0b0000_0101);
mods.remove(Modifiers::SHIFT);
assert!(!mods.contains(Modifiers::SHIFT));
let both = Modifiers::from_bits_truncate(
    Modifiers::SHIFT.bits() | Modifiers::CTRL.bits(),
);
assert!(both.contains(Modifiers::CTRL));
assert!(!mods.contains(both)); // SHIFT was removed
```

## Errores de protocolo

```rust
use corvnox_types::{ErrorCode, ProtocolError, Result};
let err = ProtocolError::new(ErrorCode::InvalidSequence, "bad lead byte");
assert_eq!(err.code, ErrorCode::InvalidSequence);
assert_eq!(err.detail, "bad lead byte");
assert_eq!(err.to_string(), "invalid sequence: bad lead byte");
let result: Result<()> = Err(ProtocolError::new(ErrorCode::LimitExceeded, "params"));
assert_eq!(result.unwrap_err().to_string(), "limit exceeded: params");
```

`AttrFlags` y `Modifiers` exponen solo `insert`, `remove`, `contains`, `bits` y
`from_bits_truncate`; no hay sintaxis de operadores `BitOr`/`BitAnd`. Combina
flags con `insert` o con un resultado de `from_bits_truncate`.
