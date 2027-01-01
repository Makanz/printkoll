# AGENTS.md

Kommando­radsverktyg i Rust (endast std, inga externa crates). Ingen server,
ingen port och ingen token krävs.

## Bygg

```sh
cargo build --release
```

Binär: `target/release/printkoll`.

## Testa

```sh
cargo test
```

Kör enhetstester (`tests/parse.rs`) och tester mot den riktiga binären
(`tests/cli.rs`, via `CARGO_BIN_EXE_printkoll`).

## Kör

```sh
./target/release/printkoll provbok-60x40x25.stl
./target/release/printkoll provbok-60x40x25.stl --json
```

Flera filer eller en katalog ger sveptabell/JSON-array. `--help` visar alla
flaggor. Exempel på för stor del: en STL vars bbox överstiger 260 mm på z.

## CI

`.github/workflows/ci.yml` kör `cargo test` och `cargo build --release` på
push och pull request.
