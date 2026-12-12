# 0023: Use optional GPU compositing for browser map tiles

- Status: accepted
- Date: 2026-12-12

## Context

The World Playground decodes deterministic Rust-generated PNG chunks and
composites them with Canvas 2D. Drawing many cached images is a presentation
workload that can use the browser GPU without changing world-generation rules.

## Decision

Use WebGL 2 as an optional textured-tile compositor in the browser Playground.
Upload each cached chunk image to a GPU texture once, draw visible tiles as
textured quads, and release textures when matching bitmap cache entries are
evicted. Keep Canvas 2D as the fallback and for grid, site and structure
overlays.

The Rust/WASM engine remains the deterministic source of world data. This
decision does not move noise, biome selection, hydrology, vegetation or
structure generation onto the GPU. A future WebGPU compute implementation
requires a separate design and CPU-parity validation.

## Consequences

- Cached tile compositing can use the GPU on supported browsers.
- Browser compatibility does not depend on WebGL 2.
- GPU texture lifetime follows the bounded bitmap cache.
- CPU generation remains portable, deterministic and independently testable.
- GPU map presentation and GPU world generation remain separate concerns.
