# Especificación de corvnox-vt

## Responsabilidades

Máquina de estados de parser VT estilo VT500, acotada e independiente del
troceado. Almacena estado de secuencias e invoca callbacks `Perform`; no mantiene
estado de pantalla, no hace E/S, prohíbe `unsafe`, usa `alloc` y depende solo de
`corvnox-text` (`Utf8Decoder`, `Utf8Step`).

## Diseño de módulos (RFMT)

`vt/src/lib.rs` solo cablea módulos y reexporta `ParserLimits`, `Param`,
`Params`, `Parser` y `Perform`.

| Ruta | Responsabilidad |
|---|---|
| `limits.rs` | Cotas y valores por defecto de `ParserLimits` |
| `params.rs` | `Param`/`Params` públicos, `ParamsBuilder` privado del crate |
| `perform.rs` | Trait `Perform` y hooks de carga no-op por defecto |
| `parser/mod.rs` | Solo cableado; reexporta `Parser` |
| `parser/parser.rs` | Estado de `Parser`, `new`, `Default`, `reset`, `advance` |
| `parser/state.rs` | Enum privado `State` (20 estados estilo VT500) |
| `parser/control.rs` | Despacho ground texto/UTF-8 y transiciones ESC |
| `parser/csi.rs` | Entrada/parámetros/intermedios/ignore de CSI y despacho |
| `parser/strings/mod.rs` | Cableado de los parsers de cadenas de control |
| `parser/strings/osc.rs` | Búfer OSC, terminación, parseo de número/carga |
| `parser/strings/dcs.rs` | Cabecera DCS y hook |
| `parser/strings/dcs_payload.rs` | Streaming de carga DCS, aborto, drenaje ignore |
| `parser/strings/apc.rs` | Streaming de carga APC, fin/aborto |
| `parser/strings/sospm.rs` | Drenaje SOS/PM hasta ST o aborto |

## API pública

- **`ParserLimits`** (`limits.rs:7-36`): `Clone, Copy, Debug, PartialEq, Eq`,
  `Default`. Defaults: `max_params` 32, `max_subparams` 8, `max_param_value`
  65535, `max_intermediates` 4, `max_osc_bytes` 65536, `max_dcs_bytes` 4 MiB
  (`4 * 1024 * 1024`), `max_apc_bytes` 65536.
- **`Param`** (`params.rs:11-14`): `values: Vec<u32>` público, valor primario en
  índice cero seguido de subparámetros.
- **`Params`** (`params.rs:18-54`): lista acotada; `len`, `is_empty`,
  `get(index) -> Option<&[u32]>`, `value(index, default) -> u32` e `iter()` sobre
  slices de valores. Deriva `Clone, Debug, Default, PartialEq, Eq`.
- **`Perform`** (`perform.rs:6-46`): obligatorios `print(char)`, `execute(u8)`,
  `csi_dispatch(&Params, &[u8], Option<u8>, u8)`, `esc_dispatch(&[u8], u8)`,
  `osc_dispatch(u32, &[u8])`; no-op por defecto `dcs_hook(&Params, &[u8], Option<u8>,
  u8)`, `dcs_put(u8)`, `dcs_unhook()`, `dcs_abort()`, `apc_start()`, `apc_put(u8)`,
  `apc_end()`, `apc_abort()`.
- **`Parser`** (`parser/parser.rs:16-118`): `new(limits)`, `Default` (límites por
  defecto), `reset(&mut impl Perform)`, `advance(&mut impl Perform, &[u8])`.

## Comportamiento y límites

- **Ground**: ASCII bajo `0x80` se completa de inmediato: `ESC` inicia escape,
  `0x00..=0x1F` llama a `execute`, `0x7F` se ignora, otro ASCII se imprime. Una
  secuencia UTF-8 pendiente se descarta y emite `print('\u{FFFD}')` primero. Los
  bytes `>= 0x80` pasan por `Utf8Decoder`; `Char` imprime, `Invalid` -> `U+FFFD`.
- **ESC**: `[`, `]`, `P`, `_`, `X`/`^` inician CSI, OSC, DCS, APC y SOS/PM.
  `ESC \` (ST) vuelve a ground en silencio. Otros bytes finales llaman a
  `esc_dispatch`. `CAN` (`0x18`) y `SUB` (`0x1A`) ejecutan y abortan a ground; C0
  ejecuta en línea; DEL se ignora; ESC reinicia; los intermedios se acotan
  (`max_intermediates`, se descartan los extra).
- **CSI**: marcadores privados `< = > ?`; `;` separa parámetros y `:` inicia
  subparámetros; parámetros vacíos son `0`; los dígitos saturan y se limitan a
  `max_param_value`. Exceder `max_params`/`max_subparams`, o bytes malformados,
  pasa a ignore hasta el byte final sin despacho. El despacho final pasa
  parámetros, intermedios, privado y byte final. `CAN`/`SUB` abortan con
  `execute`, ESC reinicia, C0 ejecuta en línea, DEL y no-ASCII se ignoran. SGR
  como `38:2::1:2:3` llega como `[38, 2, 0, 1, 2, 3]`.
- **OSC**: termina con BEL (`0x07`) o ST (`ESC \`). Requiere al menos un dígito;
  con un `;` siguiente, los bytes posteriores son la carga, si no la carga es
  vacía (p. ej. OSC 110). El número satura en `u32::MAX`; la carga pasa literal.
  Exceder `max_osc_bytes` descarta toda la OSC hasta un terminador y suprime
  `osc_dispatch`. `CAN`/`SUB` abortan a ground; un ESC no seguido de `\` aborta y
  se reprocesa como secuencia de escape.
- **DCS**: la cabecera se parsea como CSI; cabeceras malformadas o fuera de
  límite se ignoran hasta ST. Una cabecera válida llama a `dcs_hook` y envía
  bytes con `dcs_put`; un ST limpio llama a `dcs_unhook`. Exceder `max_dcs_bytes`
  emite `dcs_abort` en el primer byte fuera de límite, detiene los puts y drena
  hasta ST sin `dcs_unhook`. `CAN`/`SUB` ejecutan y luego `dcs_abort`; otro ESC
  aborta y reprocesa.
- **APC**: `ESC _` llama a `apc_start` de inmediato; la carga llama a `apc_put`.
  Exceder `max_apc_bytes` emite `apc_abort` una vez, detiene los puts y un ST
  limpio posterior no llama a `apc_end`. `CAN`/`SUB` ejecutan y luego abortan;
  otro ESC aborta y reprocesa.
- **SOS/PM**: `ESC X` y `ESC ^` se drenan hasta ST (en silencio) o aborto.
- **Reset**: `reset(sink)` emite `dcs_abort` o `apc_abort` si hay una carga DCS o
  APC abierta, limpia estado/parámetros/intermedios/privado/búferes OSC y
  contadores, reinicia el decodificador UTF-8 y conserva los límites.

## Invariantes, no-objetivos, fronteras

- La salida es independiente del troceado; el parseo está acotado por
  `ParserLimits`; sin pánicos, `unwrap` ni `unsafe` en el código.
- DECRQCRA (`CSI ... y`) no tiene manejo especial: se despacha como CSI ordinaria
  y el consumidor aplica la política (apagado por defecto en seguridad).
- No-objetivos: pantalla/rejilla, modos, scrollback, reflow, renderizador,
  shaping, sixel/kitty, validación OSC/DCS, política de portapapeles/enlaces o
  integración con SO/kernel; sin depender de kernel, renderizador ni SO.
