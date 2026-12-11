# World playground

## Purpose

The playground is a browser-based inspection surface for procedural world output. It is not a game client and does not own world-generation rules. It calls the same Rust engine crate used by the rest of the project, compiled to WebAssembly.

## Boundaries

- `engine/` remains platform-independent and has no browser or WebAssembly dependencies.
- `playground/wasm/` is a thin adapter. It converts browser inputs into engine calls and returns presentation data.
- `playground/site/` contains the static browser interface.
- GitHub Actions builds the WebAssembly module and deploys the assembled static site to GitHub Pages.
- The browser performs generation locally; no application server or user data storage is required.

The adapter exposes the engine's deterministic `BiomeMap` renderer. The adapter exposes the deterministic `BiomeMap` renderer as PNG. There is no fixed chunk-count or pixel-count cap; dimensions, coordinate bounds, and available memory are the practical limits. Very large requests may fail safely when memory cannot be reserved.

## Current controls

- Unsigned 64-bit world seed, including random seed generation.
- Signed world origin coordinates; negative coordinates are supported.
- Local, Region and Province viewport presets.
- Map-overlay zoom controls that expand or contract the generated viewport.
- PNG biome map presentation and export.
- PNG export.
- Shareable view URLs containing the seed, origin, viewport, zoom and output mode.

## Feature boundaries

The current playground displays biome classifications only. It does not claim to display authoritative gameplay tiles, resource deposits, structures, player state, elevation or hydrology overlays.

Those views should be added through engine-owned inspection APIs. In particular, resource and structure overlays should use the same consolidated chunk gameplay overview used by gameplay responses, rather than duplicating procedural rules in browser JavaScript. Terrain and climate tuning controls should wait until validated engine configuration types are public.

## Build

The adapter is excluded from the root Cargo workspace and has its own manifest and target directory:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100 --locked
cargo build --release --manifest-path playground/wasm/Cargo.toml --target wasm32-unknown-unknown
mkdir -p dist/pkg
wasm-bindgen --target web --out-dir dist/pkg playground/wasm/target/wasm32-unknown-unknown/release/playground.wasm
cp -R playground/site/. dist/
```

Serve `dist/` over HTTP; browser ES modules and WebAssembly should not be tested through `file://`.

## Deployment

The `.github/workflows/playground.yml` workflow builds on relevant pull requests and deploys on pushes to `main`. It configures GitHub Pages to use GitHub Actions and deploys through the `github-pages` environment.
