# Uso de las librerías

Consume los crates como dependencias por ruta (o desde repositorios separados
tras la división, conservando los nombres `corvnox-*`).

```toml
[dependencies]
corvnox-types = { path = "../libs/types" }
corvnox-text = { path = "../libs/text" }
corvnox-vt = { path = "../libs/vt" }
```

## Primitivas compartidas

```rust
use corvnox_types::{
    AttrFlags, Attrs, CellPos, ColorSpec, ErrorCode, Modifiers, ProtocolError, Rgb8,
    UnderlineStyle,
};
let pos = CellPos::new(2, 4);
assert_eq!((pos.row, pos.col), (2, 4));
let mut flags = AttrFlags::empty();
flags.insert(AttrFlags::BOLD);
flags.insert(AttrFlags::ITALIC);
let attrs = Attrs {
    fg: ColorSpec::Rgb(Rgb8::new(0xEC, 0xEF, 0xF1)),
    bg: ColorSpec::Default,
    flags,
    underline: UnderlineStyle::Curly,
    underline_color: Some(ColorSpec::Indexed(4)),
};
assert!(attrs.flags.contains(AttrFlags::BOLD));
let mut mods = Modifiers::empty();
mods.insert(Modifiers::SHIFT);
assert!(mods.contains(Modifiers::SHIFT));
let err = ProtocolError::new(ErrorCode::PayloadTooLarge, "osc cap");
assert_eq!(err.to_string(), "payload too large: osc cap");
```

## Decodificación de texto y clústeres

```rust
use corvnox_text::{Cluster, ClusterTable, Utf8Decoder, Utf8Step, char_width};
let mut decoder = Utf8Decoder::new();
let mut text = String::new();
for byte in "café".bytes() {
    if let Utf8Step::Char(ch) = decoder.feed(byte) {
        text.push(ch);
    }
}
assert_eq!(text, "café");
assert_eq!(char_width('中'), 2);
let mut cluster = Cluster::new('e');
assert!(cluster.try_push('\u{0301}'));
let mut table = ClusterTable::new();
let id = table.intern(cluster);
assert_eq!(table.get(id).map(Cluster::text), Some("e\u{0301}"));
```

## Parseo de un flujo VT

`corvnox-vt` informa eventos semánticos mediante `Perform`; el consumidor
decide qué significa cada secuencia.

```rust
use corvnox_vt::{Params, Parser, ParserLimits, Perform};
#[derive(Default)]
struct Sink { events: Vec<String> }
impl Perform for Sink {
    fn print(&mut self, ch: char) { self.events.push(format!("print {ch}")); }
    fn execute(&mut self, byte: u8) { self.events.push(format!("exec {byte:#04x}")); }
    fn csi_dispatch(&mut self, p: &Params, i: &[u8], private: Option<u8>, fin: u8) {
        self.events.push(format!("csi {} {:?} {:?} {}", p.value(0, 0), private, i, fin as char));
    }
    fn esc_dispatch(&mut self, _i: &[u8], fin: u8) {
        self.events.push(format!("esc {}", fin as char));
    }
    fn osc_dispatch(&mut self, n: u32, p: &[u8]) {
        self.events.push(format!("osc {n} {}", String::from_utf8_lossy(p)));
    }
}
let limits = ParserLimits { max_osc_bytes: 32, ..ParserLimits::default() };
let mut parser = Parser::new(limits);
let mut sink = Sink::default();
parser.advance(&mut sink, b"\x1b[1;2H\x1b]0;title\x07ok");
parser.reset(&mut sink);
assert_eq!(sink.events.len(), 4);
```

Cada crate tiene ejemplos más completos en su propio `docs/es/03-usage.md`:
[`types`](../../types/docs/es/03-usage.md),
[`text`](../../text/docs/es/03-usage.md),
[`vt`](../../vt/docs/es/03-usage.md).
