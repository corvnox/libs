# corvnox-vt — compilación

## Paquete

- `corvnox-vt`, carpeta `vt/`, versión `0.1.0`, edición 2024, MSRV `1.100`,
  licencia `GPL-3.0-or-later`.
- Dependencia: `corvnox-text = { path = "../text" }`; transitivamente
  `corvnox-types`; sin crates de terceros.
- `#![no_std]` con `extern crate alloc` (`Vec` para parámetros, intermedios, OSC).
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
cargo test -p corvnox-vt
cargo clippy -p corvnox-vt --all-targets -- -D warnings
```

## Pruebas

`vt/tests/common/mod.rs` define `Event`, `RecordingSink` y los ayudantes `run`,
`run_default`, `run_bytewise`, `run_chunks`, `run_unchunked`. Suites:

- `csi.rs` — marcadores privados, parámetros/subparámetros, separadores,
  limitación, overflow ignore-hasta-final, abortos CAN/SUB, reinicio ESC,
  controles/DEL/no-ASCII en línea, secuencias malformadas, tope de intermedios.
- `escape.rs` — bytes finales, intermedios y tope, ST, CAN/SUB, reinicio ESC,
  controles/bytes ignorados en línea, drenaje SOS/PM.
- `osc.rs` — terminación BEL/ST, saturación de número y requisito de `;`, cargas
  UTF-8/binarias crudas, descarte por overflow, aborto/reproceso.
- `dcs.rs` — hook/put/unhook limpio, aborto CAN/SUB, aborto por tope, ignorar
  cabecera malformada, reparseo ESC, ST entre trozos, aborto por `reset`.
- `apc.rs` — start/puts/end en ST, aborto por tope que suprime el fin, aborto
  CAN/SUB, reproceso ESC, aborto por `reset`.
- `utf8.rs` — ASCII/controles/DEL, cada frontera de troceado multibyte,
  secuencias inválidas a `U+FFFD`, UTF-8 pendiente y luego control/ESC,
  invariancia de troceado en flujo mixto, `reset` limpia estado y decodificador.
- `fuzz.rs` — LCG determinista sobre bytes hostiles/aleatorios (3.000
  iteraciones) comparando sin trocear, byte a byte, troceado aleatorio y troceado
  fijo con límites por defecto y ajustados; sin pánicos y sin dependencia del
  troceado.

Añade pruebas en `tests/<area>.rs` con `mod common;` si reutilizas el sink;
conserva la cabecera `// SPDX-License-Identifier: GPL-3.0-or-later`.

## CI y licencia

`libs/.github/workflows/ci.yml` ejecuta formato, clippy `-D warnings` y pruebas
del workspace sobre Rust 1.100.0 para pushes a `main` y pull requests. Cada
archivo fuente y de pruebas lleva
`// SPDX-License-Identifier: GPL-3.0-or-later`; el `LICENSE`/`NOTICE` del
workspace cubre el código y la documentación es CC BY-SA 4.0.
