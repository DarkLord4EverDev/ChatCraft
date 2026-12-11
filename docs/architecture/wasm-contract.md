# Rust and WebAssembly inspection contract

## Boundary

The Rust engine owns generation and gameplay meaning. The WASM crate is a thin adapter that accepts browser inputs, calls engine APIs, and serializes results. Browser JavaScript owns interaction and presentation only. It must not duplicate terrain, climate, biome, site, resource, or structure placement rules.

## Current state

The adapter exposes chunk rendering and chunk inspection operations. Current inspection includes biome distribution and generated site information. The Playground remains primarily biome-focused; resource and structure rendering are not yet fully connected.

## Target generic overview

The intended boundary is one chunk overview response, aggregated rather than verbose per tile:

- Chunk identity and world seed.
- Biome distribution and optional terrain/hydrology summaries.
- Sites with stable IDs, kinds, categories, anchors, and activities.
- Structures with stable IDs, kinds, categories, anchors, and footprints.
- Resource summaries grouped by kind/site, with representative coordinates.
- Explicit state markers distinguishing unknown/unloaded mutable state from known empty state.
- A schema version.

Generated descriptors must remain separate from player-specific mutable state. Do not expose Rust memory layouts as a wire contract.

## Data-driven frontend

Generic marker placement consumes coordinates and presentation hints. Generic category styling maps a small stable set of categories to symbols/colors. Inspection panels render metadata and grouped summaries. Unknown future kinds must use a generic fallback marker and label.

Adding a new Rust catalog entry should not require a frontend source change if it fits existing generic metadata. New visual primitives may require generic renderer capabilities, but individual content names and IDs remain data-driven.

## Compatibility

Schema version and generator versions are different. Schema changes affect adapter/browser interpretation; generator versions affect generated content. Update adapter and browser together for breaking schema changes.

## Validation

Test serialization shape, stable IDs, empty/unknown categories, negative and large coordinates, aggregation, and browser fallback behavior.
