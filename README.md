# Corvnox Libraries

Foundation crates for Corvnox Terminal: `types` (`no_std`, no allocator), `text`
and `vt` (`no_std` with `alloc`). All three forbid `unsafe` and have no
third-party dependencies. The workspace is a temporary grouping; each crate can
split into its own repository under the same `corvnox-*` package name.

## Layout

```text
libs/
├── Cargo.toml                 # workspace (edition 2024, resolver 3)
├── types/      # corvnox-types: shared primitives (no alloc, no deps)
├── text/       # corvnox-text: UTF-8, width, cluster interning (dep types)
└── vt/         # corvnox-vt: streaming VT parser (dep text)
```

## Build and test

```sh
cargo build --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Documentation

- Workspace docs: [docs/README.md](docs/README.md) ([English](docs/en/00-index.md) · [Español](docs/es/00-index.md))
- `corvnox-types`: [English](types/docs/en/00-index.md) · [Español](types/docs/es/00-index.md)
- `corvnox-text`: [English](text/docs/en/00-index.md) · [Español](text/docs/es/00-index.md)
- `corvnox-vt`: [English](vt/docs/en/00-index.md) · [Español](vt/docs/es/00-index.md)

## License

GPL-3.0-or-later for code; CC BY-SA 4.0 for documentation. See `LICENSE`,
`NOTICE`, and the workspace docs.
