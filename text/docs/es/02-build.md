# corvnox-text — compilación

## Paquete

- `corvnox-text`, carpeta `text/`, versión `0.1.0`, edición 2024, MSRV `1.100`,
  licencia `GPL-3.0-or-later`.
- Dependencia: `corvnox-types = { path = "../types" }`; sin crates de terceros.
- `#![no_std]` con `extern crate alloc` (`String`, `Vec`, `BTreeMap`).
- Hereda `[lints] workspace = true` (`unsafe_code = "forbid"`, `clippy::all =
  "warn"`).
- Toolchain `1.100.0` fijado en `libs/rust-toolchain.toml` con `rustfmt` y
  `clippy`.

## Comandos

Desde `libs/`:

```sh
cargo build --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Solo este crate:

```sh
cargo test -p corvnox-text
cargo clippy -p corvnox-text --all-targets -- -D warnings
```

## Pruebas

- `text/tests/utf8.rs` prueba decodificación multibyte en cada frontera de
  troceado, flujos mixtos ASCII/multibyte, entradas inválidas (bytes iniciales/
  continuaciones/overlong/sustitutos/fuera de rango) y recuperación tras
  secuencias incompletas.
- `text/tests/width.rs` comprueba anchos ASCII/CJK/ancho completo/emoji/formato/
  control, escalares de ancho cero de keycap/etiquetas/VS y modificadores emoji.
- `text/tests/cluster.rs` y `text/tests/sequences.rs` cubren combinantes, ZWJ,
  VS16/VS15, modificadores de tono de piel, keycaps, banderas de etiquetas,
  pares de indicadores regionales, deduplicación y el tope UTF-8 de 64 bytes.
- `text/tests/deterministic.rs` ejecuta comprobaciones deterministas tipo
  property test de invariancia de troceado y pushes/rechazos acotados.
- `text/src/tables/width.rs` tiene pruebas unitarias privadas de tablas
  ordenadas/disjuntas y cobertura keycap/etiquetas/formatos/modificadores.
- Añade pruebas de integración en `tests/*.rs` (`mod common;` solo si hace falta
  un ayudante compartido) y conserva la cabecera
  `// SPDX-License-Identifier: GPL-3.0-or-later`.

## CI y licencia

`libs/.github/workflows/ci.yml` ejecuta formato, clippy `-D warnings` y pruebas
del workspace sobre Rust 1.100.0 para pushes a `main` y pull requests. Cada
archivo fuente y de pruebas lleva
`// SPDX-License-Identifier: GPL-3.0-or-later`; el `LICENSE`/`NOTICE` del
workspace cubre el código y la documentación es CC BY-SA 4.0.
