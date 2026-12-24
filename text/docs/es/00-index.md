# corvnox-text — índice

`corvnox-text` (`text/`) contiene primitivas de política de texto para Corvnox
Terminal: decodificación UTF-8 incremental byte a byte, clasificación de ancho
de celda con tablas fijadas y ensamblado de clústeres tipo grafema con interning
estable.

El crate es `#![no_std]` con `alloc`, `#![forbid(unsafe_code)]` y sin
dependencias de terceros (`text/src/lib.rs:1-21`). Depende de `corvnox-types`
solo para `ErrorCode` y `ProtocolError` del interning de clústeres. No tiene E/S,
relojes, datos de locale, normalización ni segmentación UAX #29 completa.

## Mapa de documentación

- [01-specification.md](01-specification.md) — módulos, API pública, política de
  unión de clústeres, tablas de ancho, invariantes, no-objetivos, fronteras.
- [02-build.md](02-build.md) — datos del paquete, comandos, pruebas, licencia.
- [03-usage.md](03-usage.md) — ejemplos de decodificador, ancho, clúster,
  clúster acotado y `ClusterTable`.
- [04-requirements.md](04-requirements.md) — requisitos, seguridad,
  compatibilidad, pendientes, próximos pasos.

English: [../en/00-index.md](../en/00-index.md). Índice del workspace:
[../../../docs/es/00-index.md](../../../docs/es/00-index.md).

## Dependencias y consumidores

Dependencias: `corvnox-types` (dependencia por ruta, solo valores de error); sin
crates externos. [`corvnox-vt`](../../../vt/docs/es/00-index.md) usa
`Utf8Decoder` y `Utf8Step` para la recuperación UTF-8 en estado ground. Futuras
capas de pantalla, scrollback, selección y renderizador podrán usar las APIs de
ancho y clústeres.

## Estado actual

Versión `0.1.0`, edición 2024, MSRV 1.100, licencia `GPL-3.0-or-later`. Las
pruebas de integración en `text/tests/{utf8,width,cluster,sequences,deterministic}.rs`
cubren fronteras de troceado UTF-8 y entradas inválidas, clasificación de ancho
con modificadores de emoji/keycaps/etiquetas/VS, uniones de clústeres
(combinantes, ZWJ, VS16/VS15, indicadores regionales, modificadores de emoji,
tope de bytes), interning, invariancia de troceado y invariantes acotadas de
clúster. Pruebas unitarias en `text/src/tables/width.rs` verifican tablas
ordenadas/disjuntas y cobertura. El crate es pre-1.0.

## Licencia

Código: GPL-3.0-or-later. Documentación: CC BY-SA 4.0.
