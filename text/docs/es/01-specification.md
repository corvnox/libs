# Especificación de corvnox-text

## Responsabilidades

Decodificación UTF-8 incremental entre trozos arbitrarios, clasificación de ancho
de celda escalar y ensamblado/interning conservador de clústeres. `#![no_std]`
con `alloc`, `#![forbid(unsafe_code)]`; depende solo de `corvnox-types`.

## Diseño de módulos (RFMT)

`text/src/lib.rs` solo cablea módulos (`extern crate alloc;`, declaraciones de
módulos, reexportaciones explícitas).

| Ruta | Responsabilidad | Elementos públicos |
|---|---|---|
| `utf8.rs` | Decodificación UTF-8 byte a byte | `Utf8Decoder`, `Utf8Step` |
| `width.rs` | Clasificación de ancho escalar | `char_width`, `is_zero_width`, `is_regional_indicator` |
| `cluster.rs` | Ensamblado e interning de clústeres | `Cluster`, `ClusterTable` |
| `tables/width.rs` | Rangos estáticos de ancho ordenados | privado; solo prueba interna |

`tables/mod.rs` es solo cableado; `tables/width.rs` contiene las tablas fijadas,
ordenadas y no solapadas `ZERO_WIDTH_RANGES` y `WIDE_RANGES`.

## API pública

- **`Utf8Step`** (`utf8.rs:11-18`): `Pending` (multibyte parcial en búfer),
  `Char(char)` (escalar completo), `Invalid` (entrada inválida; decodificador
  reiniciado).
- **`Utf8Decoder`** (`utf8.rs:22-100`): `new()` / `Default` (vacío),
  `is_pending()`, `reset()`, `feed(byte) -> Utf8Step`. Los bytes ASCII menores
  que `0x80` se completan de inmediato. Bytes iniciales aceptados:
  `0xC2..=0xDF` (2 bytes), `0xE0..=0xEF` (3), `0xF0..=0xF4` (4); otros son
  inválidos. Los bytes de continuación deben cumplir `byte & 0xC0 == 0x80`. Las
  secuencias completas se validan con `core::str::from_utf8`, que rechaza formas
  overlong, sustitutos y valores fuera de rango. El decodificador se reinicia
  tras cada secuencia completa o inválida; un byte inválido se consume y devuelve
  `Invalid` sin estado en búfer.
- **`char_width(c) -> u8`** (`width.rs:14-20`): devuelve `0`, `1` o `2`. El ancho
  cero tiene prioridad (`is_zero_width`), luego `WIDE_RANGES` da `2` y el resto
  es `1`. `is_zero_width(c)` es verdadero para controles (`char::is_control`) o
  rangos de ancho cero (marcas combinantes, caracteres de formato, selectores de
  variación, ZWJ, controles bidi). `is_regional_indicator` coincide con
  `U+1F1E6..=U+1F1FF`. La búsqueda es binaria sobre tablas estáticas.
- **`Cluster`** (`cluster.rs:29-104`): `new(ch)` guarda un escalar; un escalar de
  ancho cero aislado recibe ancho `1`, si no `char_width(ch)`. Accesores
  `text() -> &str`, `width() -> u8`; `try_push(ch) -> bool` extiende el clúster o
  devuelve `false` sin modificarlo.
- **`ClusterTable`** (`cluster.rs:108-159`): `new()` / `Default`; `try_intern` e
  `intern` deduplican por texto y asignan ids `u32` secuenciales desde `0`;
  `get(id) -> Option<&Cluster>`, `len()`, `is_empty()`. `try_intern` devuelve
  `ProtocolError` con `ErrorCode::LimitExceeded` si se agota el espacio de ids
  `u32`; `intern` devuelve `u32::MAX` y nunca hace panic.

## Política de unión de clústeres y cotas

`try_push` es conservador, no una implementación completa de UAX #29:

- Los escalares de ancho cero siempre extienden el clúster; `U+FE0F` (VS16) eleva
  el ancho de `1` a `2`.
- Cualquier escalar tras un ZWJ final (`U+200D`) extiende el clúster y eleva el
  ancho a al menos `2` cuando ese escalar es ancho.
- Exactamente dos indicadores regionales forman un clúster de ancho 2; un tercero
  se rechaza.
- Cualquier otro caso se rechaza sin modificar el clúster.
- `MAX_CLUSTER_BYTES = 64` (`cluster.rs:25`) limita la longitud UTF-8 de un
  clúster; un push que superaría 64 bytes se rechaza antes de mutar.

## Invariantes, no-objetivos, fronteras

- Las tablas de ancho están ordenadas por inicio y no se solapan, verificado por
  `tables/width.rs::tests::tables_are_sorted_and_disjoint`.
- Sin pánicos, `unwrap` ni `unsafe` en el código de librería; clústeres y tablas
  están acotados.
- No-objetivos: segmentación completa de grafemas, normalización, bidi, anchos
  dependientes de locale, anchos mayores que 2, scripts de generación de tablas y
  políticas de terminal. `corvnox-text` no debe depender de `corvnox-vt`, kernel,
  renderizador ni sistema operativo.
