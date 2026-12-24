# Uso de corvnox-text

```toml
[dependencies]
corvnox-text = { path = "../libs/text" }
```

## Decodificación UTF-8 incremental

```rust
use corvnox_text::{Utf8Decoder, Utf8Step};
let mut decoder = Utf8Decoder::new();
let mut out = String::new();
for byte in "Aé€𝄞".bytes() {
    match decoder.feed(byte) {
        Utf8Step::Char(ch) => out.push(ch),
        Utf8Step::Pending => {}
        Utf8Step::Invalid => out.push('\u{FFFD}'),
    }
}
assert_eq!(out, "Aé€𝄞");
assert!(!decoder.is_pending());
let mut decoder = Utf8Decoder::default();
assert_eq!(decoder.feed(0xC3), Utf8Step::Pending);
assert_eq!(decoder.feed(0xA9), Utf8Step::Char('é'));
assert_eq!(decoder.feed(0x80), Utf8Step::Invalid); // stray continuation
assert_eq!(decoder.feed(0xE2), Utf8Step::Pending);
decoder.reset();
assert!(!decoder.is_pending());
```

Los bytes inválidos se consumen y reinician el decodificador; los llamadores que
necesiten manejar un byte ASCII interruptor (como hace el parser VT) deben
comprobarlo antes de alimentar al decodificador.

## Clasificación de ancho

```rust
use corvnox_text::{char_width, is_emoji_modifier, is_regional_indicator, is_zero_width};
assert_eq!(char_width('A'), 1);
assert_eq!(char_width('中'), 2);
assert_eq!(char_width('Ａ'), 2);
assert_eq!(char_width('\u{1F600}'), 2);
assert_eq!(char_width('\n'), 0);
assert_eq!(char_width('\u{0301}'), 0);
assert_eq!(char_width('\u{200D}'), 0); // ZWJ
assert!(is_zero_width('\u{0301}'));
assert!(!is_zero_width('A'));
assert!(is_regional_indicator('\u{1F1E6}'));
assert!(!is_regional_indicator('A'));
assert!(is_emoji_modifier('🏽'));
```

## Clústeres y ensamblado acotado

```rust
use corvnox_text::Cluster;
let mut cluster = Cluster::new('e');
assert_eq!((cluster.text(), cluster.width()), ("e", 1));
assert!(cluster.try_push('\u{0301}'));
assert_eq!((cluster.text(), cluster.width()), ("e\u{0301}", 1));
let mut heart = Cluster::new('\u{2764}');
assert!(heart.try_push('\u{FE0F}')); // VS16 raises width 1 to 2
assert_eq!(heart.width(), 2);
let mut thumb = Cluster::new('👍');
assert!(thumb.try_push('🏽') && thumb.width() == 2 && thumb.text() == "👍🏽");
let mut plain = Cluster::new('a');
assert!(plain.try_push('\u{FE0E}'));
assert!(!plain.try_push('b')); // rejected, cluster unchanged
assert_eq!(plain.text(), "a\u{FE0E}");
assert_eq!(Cluster::new('\u{0301}').width(), 1); // zero-width alone = one cell
let mut flag = Cluster::new('\u{1F1E6}');
assert!(flag.try_push('\u{1F1E7}'));
assert!(!flag.try_push('\u{1F1E8}')); // only pairs join
let mut bounded = Cluster::new('a');
for _ in 0..100 { let _ = bounded.try_push('\u{0301}'); }
assert!(bounded.text().len() <= 64); // MAX_CLUSTER_BYTES
```

## Interning de clústeres

```rust
use corvnox_text::{Cluster, ClusterTable};
let mut table = ClusterTable::new();
assert!(table.is_empty());
let mut joined = Cluster::new('e');
assert!(joined.try_push('\u{0301}'));
let id = table.try_intern(joined).unwrap_or(u32::MAX);
assert_eq!(id, 0);
let mut again = Cluster::new('e');
assert!(again.try_push('\u{0301}'));
assert_eq!(table.try_intern(again), Ok(id)); // dedupes by text
assert_eq!(table.len(), 1);
assert_eq!(table.get(id).map(Cluster::text), Some("e\u{0301}"));
assert!(table.get(9).is_none());
```

`try_intern` devuelve `Err(ProtocolError)` con `ErrorCode::LimitExceeded` cuando
se agota el espacio de ids `u32`; `intern` devuelve `u32::MAX` en vez de hacer
panic.
