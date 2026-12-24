# corvnox-vt — requisitos

## Funcionales

- Parsear flujos de bytes como una máquina de estados VT500, independiente del
  troceado, y emitir callbacks `Perform`: `print`, `execute`, `csi_dispatch`,
  `esc_dispatch`, `osc_dispatch`, más hooks de DCS y APC.
- Decodificar UTF-8 ground incrementalmente con `corvnox-text::Utf8Decoder` y
  reportar bytes inválidos como `U+FFFD`; manejar C0, DEL, ESC/CSI/OSC/DCS/APC/
  SOS/PM, terminación ST y abortos CAN/SUB.
- Parsear parámetros CSI/DCS acotados (primario más subparámetros con `:`,
  marcadores privados `< = > ?`, intermedios) en `Params`/`Param`; limitar
  valores numéricos a `max_param_value`; ignorar secuencias fuera de límite o
  malformadas hasta su byte final.
- Aplicar `ParserLimits` para parámetros, subparámetros, valores, intermedios y
  topes de bytes OSC/DCS/APC; exponer el comportamiento exacto de aborto/fin ante
  overflow y en `Parser::reset`.
- Ofrecer `Parser::new`, `Parser::default`, `Parser::advance`,
  `Parser::reset(&mut impl Perform)`.

## No funcionales

- `#![no_std]` con `alloc`; sin dependencias de terceros; solo `corvnox-text` (y
  transitivamente `corvnox-types`).
- Determinista y sin efectos laterales: sin estado de pantalla, E/S, relojes,
  entorno, sistema de archivos, red ni estado global; la salida depende solo de
  bytes, estado del parser y límites.
- Memoria acotada: parámetros/intermedios y búferes respetan `ParserLimits`; las
  cargas DCS y APC no se almacenan en el parser.
- Documentos bilingües inglés/español, con 100 líneas como máximo y enlaces
  relativos válidos.

## Seguridad

- `#![forbid(unsafe_code)]` en `vt/src/lib.rs`, más el lint del workspace.
- Sin pánicos ni `unwrap` ante entrada no confiable; acceso comprobado a slices,
  aritmética saturada, límites explícitos y estados de ignore/descarte/aborto.
- Superficie DoS acotada: conteos de parámetros/subparámetros, limitación
  numérica, tope de intermedios, tope de búfer OSC con descarte de secuencia
  completa, topes de bytes DCS/APC con aborto; `reset` aborta cargas abiertas y
  limpia búferes/decodificador.
- Sin efectos laterales de política: DECRQCRA, portapapeles, enlaces,
  notificaciones y medios no se implementan aquí; el consumidor aplica defaults
  seguros (DECRQCRA apagado según el modelo de seguridad del proyecto).
- Código GPL-3.0-or-later con cabeceras SPDX; docs CC BY-SA 4.0.

## Compatibilidad

- Edición 2024, toolchain 1.100.0 fijado en el workspace, MSRV `1.100`.
- `no_std` + `alloc`; usable en objetivos con allocator global.
- API pre-1.0 (`0.1.0`); los cambios rompedores requieren actualizaciones
  coordinadas para futuros consumidores del host del parser.

## Intencionalmente no implementado todavía

- Sin modelo de pantalla/rejilla, cursor, modos, scrollback, reflow, damage
  tracking, renderizador ni codificación de entrada; el parser solo emite
  callbacks.
- Sin implementación de DECRQCRA ni compuerta apagada por defecto; la política es
  externa.
- Sin decodificación semántica de cargas OSC/DCS/APC ni gráficos sixel/kitty;
  las cargas pasan como bytes crudos.
- Sin sanitización OSC 8/enlaces, manejo de portapapeles ni cuotas de medios.
- Sin objetivos cargo-fuzz independientes en `fuzz/`.

## Benchmarks

Base con `cargo bench -p corvnox-vt` (optimizado, corrida local): `parser`
165,31 MiB/s; decode+ancho `unicode` 69,52 MiB/s. Objetivos en `vt/benches/`.

## Pruebas y próximos pasos

- `tests/csi.rs`, `escape.rs`, `osc.rs`, `dcs.rs`, `apc.rs`, `utf8.rs` cubren la
  máquina de estados y los límites; `tests/fuzz.rs` ejecuta 3.000 flujos
  pseudoaleatorios con límites por defecto y ajustados, afirmando ausencia de
  pánicos y eventos idénticos sin trocear, byte a byte y troceados;
  `tests/common/mod.rs` aporta `RecordingSink` y ayudantes; `tests/dcs.rs` y
  `tests/apc.rs` cubren abortos de `reset`.
- Los objetivos cargo-fuzz `fuzz/fuzz_parser.rs` y `fuzz/fuzz_utf8.rs` compilan;
  próximos pasos: correrlos con libFuzzer, property tests, fixtures hostiles,
  pruebas explícitas de límites y registro de desviaciones conocidas.
