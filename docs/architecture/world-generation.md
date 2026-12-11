# World generation

## Current implementation

The chatcraft-worldgen crate owns procedural algorithms and depends on
chatcraft-core only for stable world identity and coordinates.

The initial implementation includes:

- A Noise2D sampling interface and a FastNoise Lite adapter.
- Perlin, OpenSimplex2, OpenSimplex2S, Value, and Cellular algorithm options.
- f64 coordinate sampling.
- SplitMix64 random streams derived from a world seed and subsystem ID.
- A two-layer terrain prototype: low-frequency continentalness plus
  higher-frequency elevation detail.
- Deterministic 64x64 chunk generation in row-major order.
- Independent climate fields for temperature and moisture.
- A first-pass biome classifier for ocean, beach, desert, grassland, forest,
  taiga, tundra, swamp, and mountain.
- A grid-based D8 drainage solver with deterministic flow accumulation.
- A local benchmark executable for 64x64 and 256x256 sampling workloads.

## Climate and biome model (initial)

Climate generation has its own temperature and moisture noise streams, so
changing climate sampling does not perturb terrain generation. The initial
latitude model treats the world's y-axis as latitude: y=0 is the equator and
the configured latitude span reaches the polar band. The default span is
100,000 tiles; values beyond it remain in the polar band.

Temperature combines a broad latitude gradient, a smaller deterministic
temperature variation, and cooling for positive terrain elevation. Humidity
is a normalized moisture-noise field. It is a moisture proxy, not a physical
precipitation, evaporation, or water-budget simulation.

Biome classification consumes continuous terrain and climate samples. Its
thresholds are deliberately provisional. In particular, the current terrain
field has not been calibrated to a global sea level, so ocean and beach
thresholds are placeholders rather than a finalized coastline model. The
classifier is kept separate from sampling so thresholds can be tuned without
changing terrain or climate fields.

## Drainage model (initial)

The drainage solver accepts a row-major rectangular elevation grid and routes
each cell to its steepest strictly lower neighbor among the eight surrounding
cells (D8). Equal-height neighbors are not connected, so the graph is acyclic.
Flow accumulation counts upstream cells, including the receiving cell, and is
computed in descending elevation order. A river mask is derived from an
inclusive flow-accumulation threshold.

This is a local grid primitive, not yet a complete world hydrology system.
Local depressions remain sinks; depression filling/breaching, lakes, rainfall,
infiltration, river width, and cross-region continuity are not implemented.
Callers must choose a grid resolution and provide adequate neighboring context
(typically a halo) before stitching drainage across chunk or region boundaries.
River thresholds must be calibrated to the selected grid scale.

## Determinism contract

For a fixed generator version, seed, coordinates, and configuration, generation
must return the same values on the same supported implementation. Tests cover
repeatability, distinct seeds, negative chunk coordinates, and chunk/sample
consistency.

Cross-platform bit-for-bit floating-point identity has not yet been established.
Do not use generated floating-point output as a durable compatibility contract
until CI has tested the supported architectures and a versioning policy exists.

Random stream IDs are stable constants owned by their subsystem. Adding random
draws in one subsystem must not perturb another subsystem.

## Coordinate precision

Noise inputs use f64. This is more precise than f32, but f64 cannot represent
every integer above 2^53. The project must define a maximum world coordinate or
adopt a hierarchical/local-coordinate sampling strategy before claiming
precision across the entire i64 coordinate space.

## Benchmarking

Run:

    cargo run --release -p chatcraft-worldgen --example noise_sampling

The harness reports samples per second for 64x64 and 256x256 grids and chunk
throughput for the two-layer terrain prototype. Results depend on the CPU,
compiler, optimization settings, thermal state, and workload. Record the
machine and toolchain alongside any comparison. Do not add noisy microbenchmark
thresholds to ordinary pull-request CI.

## Not implemented yet

- Calibrated coast shaping, erosion, and caves.
- Resource and structure placement.
- Chunk caching, region persistence, or rendering.
- Cross-platform bitwise deterministic floating-point guarantees.
