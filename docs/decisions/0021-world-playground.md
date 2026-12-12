# Decision 0021: browser playground uses the Rust engine through WebAssembly

## Status

Accepted

## Context

Procedural generation and rendering need a visual inspection surface before gameplay systems build on them. A JavaScript reimplementation would risk drifting from the actual engine.

## Decision

- Compile a thin Rust adapter against the existing engine crate for `wasm32-unknown-unknown`.
- Keep browser bindings and UI outside the engine crate.
- Use a static HTML, CSS and JavaScript site deployed through GitHub Pages.
- Expose deterministic biome output from the engine's `BiomeMap` renderer.
- Expose versioned chunk summaries from the engine's canonical `WorldLocationOverview`; clients draw one point marker per logical location, not building footprints.
- Keep the browser stateless; a view URL captures the seed, origin, viewport, zoom and output mode.
- Add inspection controls only when matching engine configuration or inspection APIs exist.

## Consequences

The Playground exercises real engine code in the browser without requiring a server. PNG and ASCII output share one generated map. Location markers use engine-owned summaries and do not imply building geometry. Resource and mutable player-state overlays remain future work.
