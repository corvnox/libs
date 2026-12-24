# Requisitos

## Funcionales

- `corvnox-types`: primitivas compartidas sin allocator para geometría, color,
  atributos, modificadores de entrada y errores de protocolo.
- `corvnox-text`: decodificación UTF-8 incremental independiente del troceado,
  clasificación de ancho escalar con tablas fijadas y ensamblado/interning
  acotado de clústeres.
- `corvnox-vt`: parser VT en streaming, acotado e independiente del troceado,
  que emite callbacks `Perform` para impresión, ejecución, CSI, ESC, OSC, DCS y
  APC, con recuperación UTF-8 vía `corvnox-text`.
- Compilar solo con el toolchain Rust fijado y sin dependencias de terceros.
- Mantener cada librería documentable y separable conservando el paquete
  `corvnox-*`.

## No funcionales

- Determinista: sin relojes, aleatoriedad, entorno, sistema de archivos, red ni
  estado global oculto; la salida del parser VT no depende del troceado.
- Memoria acotada: `ParserLimits` limita parámetros, intermedios y cargas
  OSC/DCS/APC; los clústeres se limitan a 64 bytes UTF-8 (`cluster.rs`); las
  tablas de ancho son estáticas y ordenadas.
- `no_std`: `corvnox-types` no tiene allocator; `corvnox-text` y `corvnox-vt`
  usan solo `alloc`.
- Documentación bilingüe inglés/español por workspace y crate, con 100 líneas
  como máximo y enlaces relativos válidos.

## Seguridad

- `#![forbid(unsafe_code)]` en cada crate, más el lint de workspace que deniega
  `unsafe_code`.
- El código de librería no entra en pánico ni usa `unwrap` ante entrada no
  confiable; desbordes y entrada inválida pasan a valores tipados o estados de
  descarte/ignorado. Las pruebas pueden usar aserciones y ayudantes de prueba.
- El parseo está acotado. Las cabeceras CSI/DCS por encima del límite se ignoran
  hasta su byte final, el desbordamiento OSC se descarta y el de DCS/APC aborta
  sin final limpio. `Parser::reset` emite `dcs_abort`/`apc_abort` para cargas
  abiertas.
- Sin efectos laterales: el parser solo emite callbacks. Portapapeles, enlaces,
  notificaciones, medios y DECRQCRA pertenecen al consumidor.
- Código GPL-3.0-or-later con cabeceras SPDX en fuente y pruebas; docs
  CC BY-SA 4.0.

## Compatibilidad

- Edición 2024; toolchain fijado `1.100.0`; MSRV declarado `1.100`.
- `no_std`: `corvnox-types` no requiere allocator; `corvnox-text` y `corvnox-vt`
  requieren `alloc`.
- Solo existen dependencias internas por ruta.

## Intencionalmente no implementado todavía

- Sin modelo de pantalla, modos, scrollback, reflow, damage tracking,
  renderizador ni política de terminal en `corvnox-vt`.
- Sin manejo de DECRQCRA ni compuerta apagada por defecto en `corvnox-vt`; es un
  byte final CSI ordinario y el consumidor aplica la política.
- Sin segmentación UAX #29 completa, normalización, bidi ni anchos más allá de
  0/1/2 en `corvnox-text`; las uniones de clúster son conservadoras.
- Sin serialización, ayudantes de validación ni resolución de color en
  `corvnox-types`.
- Sin objetivos cargo-fuzz en `fuzz/`; `vt/tests/fuzz.rs` contiene una prueba
  determinista de troceado pseudoaleatorio.

## Pruebas y próximos pasos

- Pruebas: `types/tests/primitives.rs` (constructores, flags, errores,
  presupuestos de tamaño); `text/tests/text.rs` (fronteras UTF-8, entrada
  inválida, anchos, clústeres, interning, tope de 64 bytes); `vt/tests/*.rs`
  (CSI, ESC, OSC, DCS, APC, UTF-8, invariancia byte a byte/aleatoria);
  `tables/width.rs` (tablas ordenadas/disjuntas).
- Próximos pasos: property tests y objetivos cargo-fuzz para parser y
  decodificador, más cobertura Unicode de anchos/clústeres con snapshots
  versionados, fixtures dorados de flujos y trabajos `cargo-deny`/auditoría en
  CI.
