# 0003: Keep noise behind an engine-owned interface

- Status: Accepted
- Date: 2026-12-11

## Context

World generation needs several noise families and may eventually need different
implementations for scalar, batch, or hardware-accelerated workloads. Selecting
a library solely from published benchmark numbers is risky: results depend on
CPU features, compiler flags, sample layout, coordinate frequency, and workload.

FastNoise Lite provides a portable Rust implementation of Perlin, OpenSimplex2,
OpenSimplex2S, Value, Cellular, fractal modes, and domain warping. Its API
supports f64 sampling coordinates when its f64 feature is enabled; its frequency setting and returned sample values remain f32. The
quick-noise project advertises high-throughput SIMD and uniform-grid paths,
but its published figures are project benchmarks, not independent results for
ChatCraft's chunk-generation workload.

## Decision

Use FastNoise Lite 1.1.1 as the initial portable implementation, behind
ChatCraft's Noise2D trait. Enable f64 sampling to preserve more coordinate
precision than f32 at large world positions.

Do not expose third-party types from the engine API. Keep algorithm selection
and configuration in ChatCraft-owned types. Add repeatable local benchmarks
for 64x64 chunk-sized and 256x256 grids, and compare representative algorithms
on actual deployment hardware before optimizing or replacing the backend.

## Consequences

- The engine can evaluate another implementation without changing terrain
  consumers.
- FastNoise Lite is a baseline, not a permanent commitment.
- Published quick-noise performance figures are a reason to benchmark it later,
  not evidence that it will be faster for ChatCraft.
- f64 does not provide exact integer representation across the full i64 range;
  world-size limits and coordinate precision need an explicit policy.
- The initial terrain blend is a prototype signal, not a final heightmap,
  biome model, or playable world specification.
