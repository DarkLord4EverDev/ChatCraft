# World playground

## Purpose

The playground is a browser-based inspection tool for procedural world output. It is not a game client and does not own world-generation rules. It calls the same Rust engine crate used by the rest of the project, compiled to WebAssembly.

## Boundaries

- `engine/` remains platform-independent and has no browser or WebAssembly dependencies.
- `playground/wasm/` is a thin adapter. It validates browser-facing inputs and calls engine APIs.
- `playground/site/` contains the static browser interface.
- GitHub Actions builds the WebAssembly module and deploys the assembled static site to GitHub Pages.
- The browser performs generation locally; no application server or user data storage is required.

The adapter currently exposes the existing deterministic `BiomeMap` PNG and ASCII renderers. It does not reimplement terrain, climate, or biome classification in JavaScript.

## Controls

The first version exposes world seed, map origin, width, height, PNG preview/export, and ASCII output. Map dimensions are bounded by the engine's `MAX_MAP_PIXELS` limit.

Terrain and climate parameter sliders are intentionally not exposed yet: the current engine generator uses fixed internal configuration. Adding UI controls before the engine has validated, explicit configuration types would create misleading controls that do not actually tune generation.

Likewise, resource and structure overlays are deferred until the engine exposes a stable consolidated render-data API. The current site generator needs environment candidates and the resource generator needs configured rules; the playground must not fabricate these independently.

## Build

The standalone adapter is excluded from the root Cargo workspace and has its own manifest:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100 --locked
cargo build --release --manifest-path playground/wasm/Cargo.toml --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir dist/pkg target/wasm32-unknown-unknown/release/playground.wasm
cp -R playground/site/. dist/
```

Serve `dist/` over HTTP; browser ES modules and WebAssembly should not be tested through `file://`.

## Deployment

The `.github/workflows/playground.yml` workflow builds on relevant pull requests and pushes to `main`. A push to `main` uploads and deploys the Pages artifact.

In repository settings, GitHub Pages must use **GitHub Actions** as its build and deployment source. The workflow uses the `github-pages` environment.

## Future extensions

Add controls only when corresponding engine configuration or inspection APIs exist. Likely additions are terrain/climate configuration, elevation and hydrology layers, world-site/resource overlays, chunk inspection, and map scale controls. Each should call engine-owned APIs and have deterministic tests.
