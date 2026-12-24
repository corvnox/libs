# corvnox-types — compilación

## Paquete

- `corvnox-types`, carpeta `types/`, versión `0.1.0`, edición 2024, MSRV `1.100`,
  licencia `GPL-3.0-or-later`.
- Sin dependencias (sin `[dependencies]` en `types/Cargo.toml`).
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
cargo test -p corvnox-types
cargo clippy -p corvnox-types --all-targets -- -D warnings
```

## Pruebas

`types/tests/primitives.rs` importa mediante `corvnox_types` y cubre
constructores, valores por defecto, bit flags y truncamiento, valores por defecto
de `Attrs` y estilos de subrayado, flags de modificadores, display de
`ProtocolError` y presupuestos de tamaño. Añade un archivo `tests/*.rs` o amplía
`primitives.rs`; conserva la cabecera
`// SPDX-License-Identifier: GPL-3.0-or-later`. No hay pruebas unitarias privadas
en `src/` ni dependencias externas de prueba.

## CI

`libs/.github/workflows/ci.yml` ejecuta la comprobación de formato del workspace,
clippy con `-D warnings` y `cargo test --workspace` sobre Rust 1.100.0 para
pushes a `main` y pull requests. `libs/deny.toml` permite solo
`GPL-3.0-or-later` e ignora los crates privados del workspace.

## Cabeceras de licencia

Los archivos fuente y de pruebas empiezan con
`// SPDX-License-Identifier: GPL-3.0-or-later`. El `LICENSE`/`NOTICE` del
workspace cubren el código; la documentación es CC BY-SA 4.0.
