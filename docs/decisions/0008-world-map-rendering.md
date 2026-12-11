# 0008: Keep world-map rendering inside a presentation-only engine module

- Status: accepted
- Date: 2026-12-11

## Context

The engine now generates deterministic terrain and climate fields and classifies
biomes, but there is no way to inspect a generated area without writing
one-off tooling. A map output path is useful for validating generation and
will later support chat and web adapters.

## Decision

Add a presentation-only world::rendering module that creates bounded biome
viewports from absolute world coordinates and exposes ASCII and PNG encoders.
The module may depend on the engine's existing generators and a small PNG
encoding library, but it must not mutate world state, assign gameplay tile IDs,
write files, or depend on a client/platform framework.

Map dimensions are validated before allocation and capped at 1,048,576 pixels.
The initial palette and biome thresholds are explicitly provisional.

## Consequences

- Procedural output can be inspected in CI tests and consumed by future adapters.
- ASCII output provides a dependency-light representation; PNG bytes provide a
  portable raster representation.
- Rendering remains separate from terrain generation and authoritative chunk
  data.
- The first implementation favors correctness and bounded memory over caching,
  zoom levels, labels, or rendering throughput optimizations.
