# corvnox-types — requisitos

## Funcionales

- Primitivas compartidas para geometría (`CellPos`, `CellSize`, `PixelRect`),
  colores (`Rgb8`, `ColorSpec`), atributos (`AttrFlags`, `UnderlineStyle`,
  `Attrs`), modificadores de entrada (`Modifiers`) y errores tipados
  (`ErrorCode`, `ProtocolError`, `Result<T>`).
- Constructores `const` y operaciones de bit-flags (`empty`, `insert`, `remove`,
  `contains`, `bits`, `from_bits_truncate`) con enmascarado determinista de bits
  indefinidos.
- `ProtocolError` implementa `core::error::Error` con display estable `"{code}:
  {detail}"` y detalles estáticos.
- Todos los tipos derivan `Clone, Copy, Debug, Default, PartialEq, Eq, Hash`.

## No funcionales

- `#![no_std]` sin allocator y sin dependencias (`types/Cargo.toml`).
- Funciones puras y datos planos: sin relojes, entorno, sistema de archivos, red,
  aleatoriedad ni estado global.
- Presupuestos de tamaño verificados por
  `tests/primitives.rs::primitive_size_budgets`.
- Documentos bilingües inglés/español, con 100 líneas como máximo y enlaces
  relativos válidos.

## Seguridad

- `#![forbid(unsafe_code)]` en `types/src/lib.rs`, más el lint del workspace.
- Sin pánicos ni `unwrap`/`expect` en el código de librería; todo método es total.
- Sin parseo de entrada no confiable ni efectos laterales; el crate solo almacena
  y compara valores. Política, validación y pantalla pertenecen a los
  consumidores.
- Código GPL-3.0-or-later con cabeceras SPDX; docs CC BY-SA 4.0.

## Compatibilidad

- Edición 2024, toolchain 1.100.0 fijado en el workspace, MSRV `1.100`.
- `no_std` y sin allocación; usable en cualquier objetivo con `core`.
- API pre-1.0 (`0.1.0`); los cambios rompedores requieren coordinación con
  `corvnox-text` y futuros consumidores.

## Intencionalmente no implementado todavía

- Sin parseo ni formateo de atributos SGR/VT.
- Sin resolución de color, búsqueda en paleta ni conversión entre espacios de
  color.
- Sin validación de límites de rejilla, aritmética de posiciones/tamaños ni
  ayudantes de intersección de rectángulos.
- Sin serialización ni traits de conversión a tipos de renderizador/SO.
- Sin operadores `BitOr`/`BitAnd` en `AttrFlags` o `Modifiers`.

## Pruebas y próximos pasos

- `types/tests/primitives.rs` cubre constructores/valores por defecto,
  bits/truncamiento de flags, valores por defecto de `Attrs`, flags de
  modificadores, display de errores y presupuestos de tamaño.
- Próximos pasos: pruebas para cada constante pública y derivación, property
  tests de truncamiento/enmascarado y ayudantes de conversión solo cuando un
  consumidor los necesite dentro de la frontera sin dependencias ni allocación.
