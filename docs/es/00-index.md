# Índice del workspace de librerías

`libs/` agrupa las librerías base de Corvnox Terminal. Cada crate tiene su
propósito, API pública y pruebas, y puede pasar a su propio repositorio
conservando el nombre de paquete `corvnox-*`.

| Carpeta | Paquete | Rol |
|---|---|---|
| `types/` | `corvnox-types` | Tipos de datos primitivos compartidos entre capas |
| `text/` | `corvnox-text` | Decodificación UTF-8, ancho de celda, interning de clústeres |
| `vt/` | `corvnox-vt` | Máquina de estados de parser VT en streaming |

El workspace no contiene binarios, código de kernel, estado de pantalla ni
dependencias de terceros.

## Mapa de documentación

- [01-architecture.md](01-architecture.md) — límites entre crates, dirección de
  dependencias, diseño RFMT y superficie pública.
- [02-build.md](02-build.md) — toolchain, comandos, CI, alta de crates y
  pruebas, cabeceras de licencia.
- [03-usage.md](03-usage.md) — dependencias y ejemplos de uso combinado.
- [04-requirements.md](04-requirements.md) — requisitos, seguridad,
  compatibilidad, pendientes, próximos pasos.

Documentación por librería: [`corvnox-types`](../../types/docs/es/00-index.md),
[`corvnox-text`](../../text/docs/es/00-index.md),
[`corvnox-vt`](../../vt/docs/es/00-index.md).
English: [../en/00-index.md](../en/00-index.md).

## Dependencias y consumidores

`corvnox-types` no tiene dependencias. `corvnox-text` usa `corvnox-types` para
`ProtocolError` y `ErrorCode`; `corvnox-vt` usa `corvnox-text` para la
decodificación UTF-8 incremental. Los consumidores previstos son futuras capas
de kernel, renderizador y apps; todavía no hay ninguno conectado.

## Estado actual

Los tres crates son versión `0.1.0`, `#![no_std]` y
`#![forbid(unsafe_code)]`. Pasan `cargo fmt`, `cargo clippy -D warnings` y
`cargo test` con Rust 1.100.0. Son librerías pre-1.0 con APIs pequeñas probadas.

## Licencia

El código es GPL-3.0-or-later; la documentación es CC BY-SA 4.0.
