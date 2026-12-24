# Uso de corvnox-vt

```toml
[dependencies]
corvnox-vt = { path = "../libs/vt" }
```

## Un sink de grabación

```rust
use corvnox_vt::{Params, Parser, ParserLimits, Perform};

#[derive(Default)]
struct Sink { events: Vec<String> }

impl Perform for Sink {
    fn print(&mut self, ch: char) { self.events.push(format!("print:{ch}")); }
    fn execute(&mut self, byte: u8) { self.events.push(format!("exec:{byte:#04x}")); }
    fn csi_dispatch(&mut self, params: &Params, inter: &[u8], private: Option<u8>, fin: u8) {
        let first = params.value(0, 0);
        let count: usize = params.iter().map(<[u32]>::len).sum();
        self.events.push(format!(
            "csi:{}:{first}:{count}:{private:?}:{inter:?}", fin as char
        ));
    }
    fn esc_dispatch(&mut self, inter: &[u8], fin: u8) {
        self.events.push(format!("esc:{}:{inter:?}", fin as char));
    }
    fn osc_dispatch(&mut self, number: u32, payload: &[u8]) {
        self.events.push(format!(
            "osc:{number}:{}", String::from_utf8_lossy(payload)
        ));
    }
    fn dcs_abort(&mut self) { self.events.push("dcs_abort".into()); }
    fn apc_end(&mut self) { self.events.push("apc_end".into()); }
    fn apc_abort(&mut self) { self.events.push("apc_abort".into()); }
}

let limits = ParserLimits { max_osc_bytes: 32, ..ParserLimits::default() };
let mut parser = Parser::new(limits);
let mut sink = Sink::default();
parser.advance(&mut sink, b"\x1b[38:2::1:2:3m\x1b]0;title\x07hi");
assert_eq!(sink.events[0], "csi:m:38:6:None:[]");
assert_eq!(sink.events[1], "osc:0:title");
assert_eq!(sink.events.len(), 4);
```

## Params y límites

`Params` solo se entrega a `csi_dispatch` y `dcs_hook`. Usa `value(index,
default)` para el valor primario, `get(index)` para el slice completo, `iter()`
para todas las entradas y `len()`/`is_empty()` para conteos. `ParserLimits`
configura `max_params`, `max_subparams`, `max_param_value`, `max_intermediates`,
`max_osc_bytes`, `max_dcs_bytes` y `max_apc_bytes`.

```rust
let mut parser = Parser::new(ParserLimits { max_apc_bytes: 2, ..ParserLimits::default() });
let mut sink = Sink::default();
parser.advance(&mut sink, b"\x1b_abcd\x1b\\");
assert!(sink.events.iter().any(|event| event == "apc_abort"));
assert!(!sink.events.iter().any(|event| event == "apc_end"));
```

## Reset

`reset(&mut sink)` limpia el estado, conserva los límites y emite
`dcs_abort`/`apc_abort` si hay una carga abierta.

```rust
let mut parser = Parser::default();
let mut sink = Sink::default();
parser.advance(&mut sink, b"\x1bPqab");
parser.reset(&mut sink);
assert!(sink.events.iter().any(|event| event == "dcs_abort"));
```

Los bytes UTF-8 inválidos se imprimen como `\u{FFFD}`; consulta
[la especificación](01-specification.md) para el comportamiento exacto de
OSC/DCS/APC/DECRQCRA y el manejo de límites. Las fronteras de troceado no cambian
la secuencia de eventos emitida.
