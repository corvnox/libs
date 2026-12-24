# Compilación y pruebas

## Toolchain y edición

- Toolchain `1.100.0` fijado en `rust-toolchain.toml`, con `rustfmt`, `clippy` y perfil minimal.
- Edición 2024; MSRV `rust-version = "1.100"` en `[workspace.package]`; resolver 3.
- Sin dependencias de crates.io; solo aristas internas por ruta (`text -> types`, `vt -> text`).

## Comandos

Desde `libs/`:

```sh
cargo build --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Por crate:

```sh
cargo test -p corvnox-types
cargo test -p corvnox-text
cargo test -p corvnox-vt
```

## CI

`.github/workflows/ci.yml` se ejecuta en pushes a `main` y pull requests con
permiso de solo lectura de contenidos sobre `ubuntu-latest`. Instala Rust 1.100.0
con `rustfmt` y `clippy`, y ejecuta la comprobación de formato, clippy con
`-D warnings` y las pruebas del workspace de arriba. Las acciones están fijadas
por SHA de commit.

`deny.toml` permite solo `GPL-3.0-or-later`, ignora crates privados del
workspace, deniega versiones duplicadas y avisos retirados (yanked). No hay
dependencias de terceros que auditar.

## Añadir un crate

1. Crear `libs/<nombre>/Cargo.toml` con `name = "corvnox-<nombre>"`; heredar
   `version`, `edition`, `rust-version`, `license`, `repository`; añadir
   `[lints] workspace = true`.
2. Añadir `"<nombre>"` a `members` en `libs/Cargo.toml`.
3. Seguir RFMT en `src/`: `lib.rs` solo cableado, módulos por responsabilidad,
   reexportaciones explícitas, `#![no_std]` cuando sea posible,
   `#![forbid(unsafe_code)]`.
4. Poner `// SPDX-License-Identifier: GPL-3.0-or-later` en cada archivo fuente y
   de pruebas.
5. Añadir una entrada en `libs/README.md` y documentación bilingüe en
   `<nombre>/docs/`.

## Añadir pruebas

Las pruebas de integración viven en `<crate>/tests/*.rs` e importan la API
pública por nombre de paquete (`corvnox_types`, `corvnox_text`, `corvnox_vt`).
Los ayudantes compartidos pueden vivir en `<crate>/tests/common/mod.rs`. Las
pruebas unitarias de elementos privados (como las tablas de ancho) permanecen en
el archivo fuente tras `#[cfg(test)] mod tests`. Cada archivo de prueba lleva la
cabecera SPDX GPL.

## Cabeceras de licencia

Los archivos fuente y de pruebas empiezan con
`// SPDX-License-Identifier: GPL-3.0-or-later`. El `LICENSE` y el `NOTICE` del
workspace cubren el código; la documentación es CC BY-SA 4.0.
