# corvnox-types — índice

`corvnox-types` (`types/`) es la librería más baja del workspace: datos planos
compartidos y ayudantes puros para geometría, colores de terminal, atributos de
celda, bits de modificadores de entrada y errores de protocolo tipados.

El crate es `#![no_std]` sin allocator, E/S, acceso al sistema operativo,
políticas, renderizado, parseo, relojes ni dependencias de terceros
(`types/src/lib.rs:1-22`). Cada elemento es un tipo `Copy` pequeño o un ayudante
de constructor/bit-flags.

## Mapa de documentación

- [01-specification.md](01-specification.md) — módulos, API pública,
  invariantes, no-objetivos, fronteras.
- [02-build.md](02-build.md) — toolchain, comandos, pruebas, licencia.
- [03-usage.md](03-usage.md) — ejemplos de cada tipo público.
- [04-requirements.md](04-requirements.md) — requisitos, seguridad,
  compatibilidad, pendientes, próximos pasos.

English: [../en/00-index.md](../en/00-index.md). Índice del workspace:
[../../../docs/es/00-index.md](../../../docs/es/00-index.md).

## Dependencias y consumidores

Sin dependencias (`types/Cargo.toml` no tiene `[dependencies]`).
[`corvnox-text`](../../../text/docs/es/00-index.md) importa `ErrorCode`,
`ProtocolError` y `Result` para errores de interning de clústeres. Las futuras
capas de kernel, renderizador y aplicación son consumidoras previstas; aún no hay
ninguna conectada.

## Estado actual

Versión `0.1.0`, edición 2024, MSRV 1.100, licencia `GPL-3.0-or-later`. La API
pública está cubierta por `types/tests/primitives.rs`. El crate es pre-1.0;
todavía son posibles cambios rompedores.

## Licencia

Código: GPL-3.0-or-later. Documentación: CC BY-SA 4.0.
