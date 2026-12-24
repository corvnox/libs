# Arquitectura del workspace

Las dependencias forman una cadena en un solo sentido:

```text
corvnox-types  <--  corvnox-text  <--  corvnox-vt
```

No hay ciclos, importaciones ascendentes, importaciones de kernel/renderizador/SO
ni dependencias de terceros.

## Responsabilidades de cada crate

- **`corvnox-types`** (`types/src/lib.rs`): datos planos y ayudantes puros para
  geometría, colores, atributos de celda, modificadores y errores de protocolo
  tipados. `#![no_std]`, sin allocator, sin dependencias, sin E/S ni políticas.
- **`corvnox-text`** (`text/src/lib.rs`): decodificación UTF-8 incremental byte a
  byte, anchos de celda conservadores por rango y clústeres tipo grafema con
  interning estable, incluidas reglas de unión de modificadores de emoji,
  keycaps, etiquetas y ZWJ. `#![no_std]` con `alloc`; depende solo de
  `corvnox-types`.
- **`corvnox-vt`** (`vt/src/lib.rs`): parser VT en streaming, acotado e
  independiente del troceado, que emite callbacks mediante `Perform`. No
  mantiene estado de pantalla, no hace E/S y depende solo de `corvnox-text`.

El `Cargo.toml` raíz fija resolver 3, edición 2024, MSRV 1.100, versión `0.1.0`,
licencia `GPL-3.0-or-later` y lints de workspace `unsafe_code = "forbid"` más
`clippy::all = "warn"`.

## Diseño de módulos (RFMT)

Cada crate sigue el estándar Responsibility-First Modular Tree (repositorio
padre: `docs/en/40-standards/05-code-structure.md`):

- `src/lib.rs` es solo cableado: `#![no_std]`, documentación del crate,
  declaraciones `mod` y reexportaciones explícitas `pub use`.
- Los módulos de primer nivel se nombran por contenido:
  - `types`: `attrs`, `color`, `error`, `geometry`, `input`.
  - `text`: `utf8`, `width`, `cluster`, más `tables/width` privado.
  - `vt`: `limits`, `params`, `perform` y `parser/` con `parser.rs`, `state.rs`,
    `control.rs`, `csi.rs` y `strings/` (`osc.rs`, `dcs.rs`, `dcs_payload.rs`,
    `apc.rs`, `sospm.rs`).
- Los `mod.rs` solo cablean hijos (`parser/mod.rs`, `strings/mod.rs`,
  `tables/mod.rs`).
- La visibilidad es mínima: privada por defecto, `pub(super)`/`pub(crate)` al
  cruzar fronteras, `pub` solo para la API prevista.

## Superficie pública

- `corvnox-types`: `AttrFlags`, `UnderlineStyle`, `Attrs`, `Rgb8`, `ColorSpec`,
  `ErrorCode`, `ProtocolError`, `Result<T>`, `CellPos`, `CellSize`, `PixelRect`,
  `Modifiers`.
- `corvnox-text`: `Utf8Decoder`, `Utf8Step`, `Cluster`, `ClusterTable`,
  `char_width`, `is_zero_width`, `is_emoji_modifier`,
  `is_regional_indicator`.
- `corvnox-vt`: `Parser`, `ParserLimits`, `Params`, `Param`, `Perform`.

Los errores compartidos suben desde `corvnox-types`; `corvnox-text` los usa para
el interning de clústeres y `corvnox-vt` reexporta solo conceptos del parser.

## Invariantes y fronteras

- El lint del workspace y cada crate prohíben `unsafe`; los errores son valores
  tipados y el código de librería no entra en pánico ni usa `unwrap` con entrada
  no confiable.
- `types` sigue sin allocator; `text` y `vt` usan `alloc`.
- `vt` no interpreta políticas de protocolo: portapapeles, enlaces, DECRQCRA,
  medios y efectos de pantalla pertenecen a la implementación de `Perform`.
- Si el workspace se separa, las aristas por ruta y los nombres `corvnox-` se
  conservan.
