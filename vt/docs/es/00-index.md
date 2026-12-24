# corvnox-vt — índice

`corvnox-vt` (`vt/`) es un parser VT en streaming, acotado e independiente del
troceado. Convierte flujos de bytes de terminal en callbacks semánticos mediante
`Perform` y no mantiene estado de pantalla.

El crate es `#![no_std]` con `alloc`, `#![forbid(unsafe_code)]` y depende solo de
`corvnox-text` para la decodificación UTF-8 incremental (`vt/src/lib.rs:1-23`).
No hace E/S, no posee rejilla, modos, scrollback ni renderizado, y no tiene
dependencias de terceros. La política de protocolo (portapapeles, enlaces,
medios, DECRQCRA, efectos de pantalla) pertenece a la implementación de
`Perform`.

## Mapa de documentación

- [01-specification.md](01-specification.md) — módulos, API pública,
  comportamiento de la máquina de estados, límites, aborto/reset, invariantes y
  no-objetivos.
- [02-build.md](02-build.md) — datos del paquete, comandos, pruebas, licencia.
- [03-usage.md](03-usage.md) — `ParserLimits`, `Params`, `Perform`, un
  `RecordingSink`, ejemplos de límites y `reset`.
- [04-requirements.md](04-requirements.md) — requisitos, seguridad,
  compatibilidad, pendientes, próximos pasos.

English: [../en/00-index.md](../en/00-index.md). Índice del workspace:
[../../../docs/es/00-index.md](../../../docs/es/00-index.md).

## Dependencias y consumidores

Dependencias: `corvnox-text` (dependencia por ruta; transitivamente
`corvnox-types`); sin crates de terceros. Consumidores: futuros host de
kernel/parser, modelo de pantalla y capas de entrada/terminal que implementen
`Perform`. Aún no hay ninguno conectado.

## Estado actual

Versión `0.1.0`, edición 2024, MSRV 1.100, licencia `GPL-3.0-or-later`. Las
pruebas de integración cubren CSI, ESC, OSC, DCS, APC, recuperación UTF-8, reset
e invariancia de troceado (incluida una prueba determinista pseudoaleatoria en
`vt/tests/fuzz.rs`). El crate es pre-1.0 con una API pequeña basada en callbacks.

## Licencia

Código: GPL-3.0-or-later. Documentación: CC BY-SA 4.0.
