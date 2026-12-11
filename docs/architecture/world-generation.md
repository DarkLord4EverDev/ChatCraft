# World generation

## Current implementation

The engine::world::generator module owns procedural algorithms. Shared world
identity and coordinates live in engine::world.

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
- Deterministic, chunk-local resource placement with stable spawn descriptors.
- A gameplay-side resource chunk that resolves spawn descriptors into mutable
  gatherable nodes without modifying generated terrain.

## Resource placement and runtime state

engine::world::resources generates immutable resource-spawn descriptors from
the world seed, absolute tile coordinates, resource kind, placement
configuration, and RESOURCE_PLACEMENT_VERSION. Each tile/resource pair is
hashed independently, so placement is independent of chunk request order and
does not consume or perturb the random streams used by terrain or climate.

ResourceKindId is deliberately separate from gameplay ItemId. The gameplay
ResourceItemMap explicitly maps kinds to item identifiers. game::ResourceChunk
turns generated descriptors into runtime ResourceNode values and supports
tile-and-kind lookup and gathering. Depletion belongs to this loaded runtime
chunk, not the procedural generator or base terrain data.

The application owns chunk-state caching and must keep a loaded ResourceChunk
alive while it is interactive. Reconstructing it from the generator resets
depletion, so a future persistence layer must restore saved depletion state
before exposing a reloaded chunk. The current implementation does not provide
persistence, regeneration, or cross-version migration.

Rules currently provide a per-million placement density, inclusive deposit
unit bounds, and a fixed yield per gathered unit. Placement is not yet
conditioned on elevation, biome, cave topology, or structures. Density and
quantities are configuration inputs, not balanced game content.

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
draws in one subsystem must not perturb another subsystem's output.

## Coordinate precision

Noise inputs use f64. This is more precise than f32, but f64 cannot represent
every integer above 2^53. The project must define a maximum world coordinate or
adopt a hierarchical/local-coordinate sampling strategy before claiming
precision across the entire i64 coordinate space.

## Benchmarking

Run:

    cargo run --release -p engine --example noise_sampling

The harness reports samples per second for 64x64 and 256x256 grids and chunk
throughput for the two-layer terrain prototype. Results depend on the CPU,
compiler, optimization settings, thermal state, and workload. Record the
machine and toolchain alongside any comparison. Do not add noisy microbenchmark
thresholds to ordinary pull-request CI.

## Not implemented yet

- Terrain-conditioned resource placement, caves, and structures.
- Calibrated coast shaping and erosion.
- Durable region persistence or depletion overlays.
- Cross-platform bitwise deterministic floating-point guarantees.
