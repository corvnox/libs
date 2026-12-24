# corvnox-text — requisitos

## Funcionales

- Decodificar UTF-8 de forma incremental con un byte por `feed`, conservando
  estado multibyte parcial entre trozos; emitir `Pending`, `Char(char)` o
  `Invalid`; reiniciar el estado tras completar, tras entrada inválida o con
  `reset()`.
- Clasificar el ancho escalar como `0`, `1` o `2` con tablas estáticas fijadas
  (`char_width`), exponer `is_zero_width`, `is_emoji_modifier` (U+1F3FB..=1F3FF)
  e `is_regional_indicator`, y mantener las tablas ordenadas y disjuntas.
- Ensamblar clústeres de forma conservadora (`Cluster::new`, `try_push`) con
  reglas de combinantes, ZWJ, VS15/VS16, modificador de tono de piel, keycap,
  etiqueta y pares de indicadores regionales; rechazar otros escalares sin mutar;
  limitar el clúster a 64 bytes UTF-8. Los modificadores extienden bases aptas
  por bloque (o un VS16 final), mantienen ancho 2 y rechazan modificadores
  repetidos y bases ASCII/latinas/de control/CJK.
- Internar clústeres por texto con ids `u32` secuenciales estables
  (`ClusterTable`); `try_intern` devuelve `ErrorCode::LimitExceeded` cuando se
  agotan los ids.

## No funcionales

- `#![no_std]` con `alloc`; sin dependencias de terceros; solo `corvnox-types`
  para valores de error compartidos.
- Determinista y puro: sin E/S, relojes, locale, entorno, sistema de archivos,
  red ni estado global; los resultados dependen solo de entradas y tablas
  estáticas. Las pruebas tipo property usan semillas pseudoaleatorias fijas.
- Trabajo acotado: búfer UTF-8 fijo de 4 bytes, búsqueda binaria de ancho, tope
  de 64 bytes por clúster, índice de interning con `BTreeMap`; las pruebas
  deterministas están acotadas.
- Documentos bilingües inglés/español, con 100 líneas como máximo y enlaces
  relativos válidos.

## Seguridad

- `#![forbid(unsafe_code)]` en `text/src/lib.rs`, más el lint del workspace.
- Sin pánicos ni `unwrap` ante entrada no confiable; `feed` usa acceso
  comprobado a slices y `core::str::from_utf8`; `Cluster::try_push` comprueba la
  longitud antes de mutar; `ClusterTable::intern` usa `unwrap_or(u32::MAX)`.
- Superficie DoS acotada: búfer UTF-8 fijo, tope de 64 bytes que rechaza
  inundaciones de combinantes/ZWJ/modificadores y espacio de ids acotado
  reportado como error tipado por `try_intern`.
- Sin efectos laterales: las primitivas de texto nunca tocan portapapeles,
  enlaces ni pantalla.
- Código GPL-3.0-or-later con cabeceras SPDX; docs CC BY-SA 4.0.

## Compatibilidad

- Edición 2024, toolchain 1.100.0 fijado en el workspace, MSRV `1.100`.
- `no_std` + `alloc`; funciona en objetivos con allocator global.
- API pre-1.0 (`0.1.0`); los cambios rompedores deben coordinarse con
  `corvnox-vt` (decodificador UTF-8) y futuros consumidores; `is_emoji_modifier`
  es aditivo.
- El kernel fija una revisión git de este repositorio; el paso meta/integración
  debe actualizarla tras este cambio (el kernel no se edita aquí).

## Intencionalmente no implementado todavía

- Sin segmentación UAX #29 completa, normalización ni bidi; las reglas de unión
  son conservadoras y la detección de base de modificador es una regla por
  bloques, no tablas exactas de propiedades Unicode. Keycaps sin VS16 quedan en
  ancho 1.
- Sin ancho sensible a locale, sin anchos distintos de 0/1/2, sin inspección
  pública de tablas ni metadatos de versión.
- Sin modo que preserve o devuelva el byte ASCII interruptor inválido desde
  `Utf8Decoder::feed`; los llamadores manejan ASCII/controles antes de alimentar.
- Sin API de expulsión/eliminación en la tabla; `ClusterTable` crece de forma
  monótona.
- Sin arnés de fuzzing en `fuzz/`.

## Pruebas y próximos pasos

- `text/tests/{utf8,width,cluster,sequences,deterministic}.rs` cubren cada
  frontera de troceado UTF-8, secuencias inválidas (bytes iniciales/
  continuaciones/overlong/sustitutos/fuera de rango), recuperación, clases de
  ancho, keycaps/etiquetas/VS, modificadores de emoji, familias ZWJ, pares de
  indicadores regionales, interning, rechazos del tope de 64 bytes y propiedades
  deterministas de troceado y cotas de clúster. `tables/width.rs` prueba
  invariantes de orden/disjunción y cobertura.
- Próximos pasos: propiedades con más escalares generados, objetivos cargo-fuzz
  para `Utf8Decoder` y `Cluster::try_push`, fixtures dorados de ancho/clúster
  con snapshot Unicode documentado y pruebas de agotamiento de ids.
