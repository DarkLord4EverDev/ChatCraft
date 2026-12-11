# Getting started

## Requirements

- Stable Rust with rustfmt and clippy.
- Node.js for browser-module syntax checks.
- For Playground builds: `wasm32-unknown-unknown` and wasm-bindgen CLI 0.2.100.
- Python and MkDocs Material to build the wiki locally.

## Engine

```sh
git clone https://github.com/DarkLord4EverDev/ChatCraft.git
cd ChatCraft
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

Workload probes:

```sh
cargo run --release -p engine --example noise_sampling
cargo run --release -p engine --example cache_workload
```

Record CPU, OS, Rust version, flags, and workload when comparing results.

## Playground

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100 --locked
cargo build --release --manifest-path playground/wasm/Cargo.toml --target wasm32-unknown-unknown
mkdir -p dist/pkg
wasm-bindgen --target web --out-dir dist/pkg playground/wasm/target/wasm32-unknown-unknown/release/playground.wasm
cp -R playground/site/. dist/
```

Serve `dist/` over HTTP; do not open browser modules and WebAssembly through `file://`.

## Wiki

```sh
python -m pip install -r requirements-docs.txt
mkdocs build --strict
```

The Pages workflow publishes the wiki under `/ChatCraft/docs/` alongside the Playground.
