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
| `width.rs` | Predicados de ancho/clase escalar | `char_width`, `is_zero_width`, `is_emoji_modifier`, `is_regional_indicator` |
| `cluster.rs` | Ensamblado e interning de clústeres | `Cluster`, `ClusterTable` |
| `tables/width.rs` | Rangos estáticos ordenados de ancho | privado; solo pruebas internas |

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
  rangos de ancho cero (marcas combinantes, formatos, selectores de variación,
  ZWJ, controles bidi, keycap U+20E3, etiquetas U+E0000..=E007F).
  `is_emoji_modifier` coincide con modificadores de tono de piel
  `U+1F3FB..=U+1F3FF` (escalares de ancho 2); `is_regional_indicator` con
  `U+1F1E6..=U+1F1FF`. La búsqueda es binaria.
- **`Cluster`** (`cluster.rs:31-132`): `new(ch)` guarda un escalar; un escalar de
  ancho cero aislado recibe ancho `1`, si no `char_width(ch)`. Accesores
  `text() -> &str`, `width() -> u8`; `try_push(ch) -> bool` extiende el clúster o
  devuelve `false` sin modificarlo.
- **`ClusterTable`** (`cluster.rs:138-189`): `new()` / `Default`; `try_intern` e
  `intern` deduplican por texto y asignan ids `u32` secuenciales desde `0`;
  `get(id) -> Option<&Cluster>`, `len()`, `is_empty()`. `try_intern` devuelve
  `ProtocolError` con `ErrorCode::LimitExceeded` si se agota el espacio de ids
  `u32`; `intern` devuelve `u32::MAX` y nunca hace panic.

## Política de unión de clústeres y cotas

`try_push` es conservador, no una implementación completa de UAX #29:

- Los escalares de ancho cero siempre extienden el clúster: combinantes,
  formatos, etiquetas, keycap U+20E3, VS15 y VS16. VS16 eleva el ancho de `1` a
  `2` y nunca baja un ancho `2`; VS15 deja el ancho intacto.
- Cualquier escalar tras un ZWJ final (`U+200D`) extiende el clúster y eleva el
  ancho a al menos `2` si es ancho (familias, profesiones y un modificador tras
  ZWJ).
- Los modificadores de tono de piel extienden una base apta para emoji: el
  último escalar (saltando un VS16 final) debe estar en `U+1F000..=U+1FAFF` o
  `U+2600..=U+27BF`, y no ser modificador ni indicador regional. El ancho pasa a
  `2`; se rechaza un modificador repetido directamente, igual que bases ASCII,
  latinas, de control y CJK (`a🏽` se rechaza).
- Los keycaps unen `base + VS16 + U+20E3` con ancho `2`; `base + U+20E3` sin
  VS16 conserva ancho `1`. Las banderas de etiquetas unen escalares de etiqueta
  de ancho cero y conservan ancho `2`. Exactamente dos indicadores regionales
  forman un clúster de ancho 2; un tercero se rechaza.
- Cualquier otro caso se rechaza sin modificar el clúster.
- `MAX_CLUSTER_BYTES = 64` (`cluster.rs:27`) limita la longitud UTF-8 de un
  clúster; un push que superaría 64 bytes se rechaza antes de mutar.

## Invariantes, no-objetivos, fronteras

- Las tablas de ancho están ordenadas por inicio y no se solapan, verificado por
  `tables/width.rs::tests::tables_are_sorted_and_disjoint`, más pruebas de
  cobertura para keycap/etiquetas/formatos de ancho cero y modificadores anchos.
- Sin pánicos, `unwrap` ni `unsafe` en el código de librería; clústeres y tablas
  están acotados. Pruebas deterministas de integración comprueban invariancia de
  troceado y pushes/rechazos acotados sin crates de terceros.
- No-objetivos: segmentación completa de grafemas, normalización, bidi, anchos
  dependientes de locale, anchos mayores que 2, scripts de generación de tablas y
  políticas de terminal. La detección de base de modificador es una regla
  conservadora por bloques, no tablas de propiedades Unicode. `corvnox-text` no
  debe depender de `corvnox-vt`, kernel, renderizador ni sistema operativo. El
  kernel fija un rev git de este repo; el paso meta/integración debe subirlo tras
  este cambio.
