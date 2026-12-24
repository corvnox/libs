# Especificación de corvnox-types

## Responsabilidades

Solo datos planos y ayudantes puros: sin E/S, sistema operativo, políticas,
renderizado, parseo, relojes, allocación ni dependencias externas
(`types/src/lib.rs`). El crate es `#![no_std]` y `#![forbid(unsafe_code)]`.

## Diseño de módulos (RFMT)

`types/src/lib.rs` declara cinco módulos y reexporta la API curada. Cada módulo es
una responsabilidad cohesionada de menos de ~100 líneas:

| Archivo | Responsabilidad | Elementos públicos |
|---|---|---|
| `attrs.rs` | Atributos de celda | `AttrFlags`, `UnderlineStyle`, `Attrs` |
| `color.rs` | Especificaciones de color | `Rgb8`, `ColorSpec` |
| `error.rs` | Valores de error de protocolo | `ErrorCode`, `ProtocolError`, `Result<T>` |
| `geometry.rs` | Geometría de rejilla/píxeles | `CellPos`, `CellSize`, `PixelRect` |
| `input.rs` | Flags de modificadores | `Modifiers` |

## API pública

- **`AttrFlags(u16)`** (`attrs.rs:8-64`): flags `BOLD`, `DIM`, `ITALIC`,
  `BLINK`, `REVERSE`, `HIDDEN`, `STRIKETHROUGH`, `OVERLINE` (bits 0..7, máscara
  `0x00FF`). Métodos: `empty`, `insert`, `remove`, `contains` (todos los flags de
  `other`), `bits`, `from_bits_truncate`. `Default` es vacío.
- **`UnderlineStyle`** (`attrs.rs:67-82`): `None` (por defecto), `Single`,
  `Double`, `Curly`, `Dotted`, `Dashed`.
- **`Attrs`** (`attrs.rs:85-97`): `fg`, `bg`, `flags`, `underline`,
  `underline_color: Option<ColorSpec>`; por defecto colores por defecto, flags
  vacíos, `UnderlineStyle::None`, color de subrayado `None`.
- **`Rgb8`** (`color.rs:6-22`): `r`, `g`, `b`; `Rgb8::new(r, g, b)`; por defecto
  negro `(0, 0, 0)`.
- **`ColorSpec`** (`color.rs:25-34`): `Default` (por defecto), `Indexed(u8)`,
  `Rgb(Rgb8)`.
- **`ErrorCode`** (`error.rs:8-30`): `InvalidSequence`, `PayloadTooLarge`,
  `LimitExceeded`, `Unsupported`; `Display` da texto en minúsculas (`"invalid
  sequence"`, `"payload too large"`, `"limit exceeded"`, `"unsupported"`).
- **`ProtocolError`** (`error.rs:33-55`): `code: ErrorCode`, `detail: &'static
  str`; `ProtocolError::new(code, detail)`. `Display` es `"{code}: {detail}"`;
  implementa `core::error::Error`.
- **`Result<T>`** (`error.rs:58`): `core::result::Result<T, ProtocolError>`.
- **`CellPos`** (`geometry.rs:6-20`): `row`, `col`; `CellPos::new(row, col)`;
  por defecto `(0, 0)`.
- **`CellSize`** (`geometry.rs:23-37`): `rows`, `cols`; `CellSize::new(rows,
  cols)`; por defecto `(0, 0)`.
- **`PixelRect`** (`geometry.rs:40-63`): `x`, `y`, `width`, `height` (`u32`);
  `PixelRect::new(...)`; por defecto todo cero.
- **`Modifiers(u8)`** (`input.rs:6-62`): flags `SHIFT`, `ALT`, `CTRL`, `SUPER`,
  `HYPER`, `META`, `CAPS_LOCK`, `NUM_LOCK` (bits 0..7, máscara `0xFF`); mismos
  métodos de bit-flags que `AttrFlags`. `Default` es vacío.

Todos los tipos públicos derivan `Clone, Copy, Debug, Default, PartialEq, Eq,
Hash`.

## Invariantes

- `from_bits_truncate` descarta bits indefinidos: `AttrFlags` enmascara a
  `0x00FF` y `Modifiers` a `0xFF`.
- Constructores y `empty()` son `const`; ningún método asigna memoria ni entra en
  pánico.
- Presupuestos de tamaño en `types/tests/primitives.rs:120-133`:
  `CellPos`/`CellSize` = dos `usize`; `PixelRect` = 16; `Rgb8` = 3; `Modifiers`
  = 1; `AttrFlags` = 2; `UnderlineStyle` = 1; `ErrorCode` = 1; `ColorSpec` <= 8;
  `Attrs` <= 24; `ProtocolError` <= 32.

## No-objetivos y fronteras

Sin parseo/formato SGR o de escape, resolución de color o búsqueda en paleta,
validación de coordenadas de rejilla, serialización, traits de conversión ni
políticas de terminal. El crate es un vocabulario de datos puro compartido hacia
arriba; no debe depender de `corvnox-text`, `corvnox-vt`, kernel, renderizador ni
código del sistema operativo.
