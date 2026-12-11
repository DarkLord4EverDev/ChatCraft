# Decision 0021: browser playground uses the Rust engine through WebAssembly

## Status

Accepted

## Context

Procedural generation and rendering need a visual inspection surface before gameplay systems build on top of them. A JavaScript reimplementation would risk drifting from the actual engine.

## Decision

- Compile a thin Rust adapter against the existing engine crate for `wasm32-unknown-unknown`.
- Keep browser bindings and UI outside the engine crate.
- Use a static HTML, CSS, and JavaScript site deployed through GitHub Pages.
- Expose the existing deterministic biome PNG and ASCII renderers first.
- Keep the browser stateless; seed and coordinates fully describe the requested preview.
- Add controls only when matching engine configuration/inspection APIs exist.

## Consequences

The playground exercises real engine code in the browser without requiring a server. The initial version deliberately limits controls to seed, origin, dimensions, and output mode. Terrain/climate tuning and structure/resource overlays require explicit engine APIs and should be implemented as separate engine changes rather than simulated in the frontend.
