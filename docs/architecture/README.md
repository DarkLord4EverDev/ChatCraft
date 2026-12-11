# Architecture

## Current shape

ChatCraft is a modular Rust monolith. The initial workspace uses one engine
crate with domain-oriented modules. Add another crate only when independent
compilation, reuse, ownership, or a dependency boundary provides a concrete
benefit.

The dependency direction should remain inward:

    platform adapters (chat, HTTP, CLI)
                  |
             application
                  |
           engine domain modules

Storage and rendering are adapters around domain data. Core rules must not
depend on a particular database, chat provider, web framework, or renderer.

## Workspace boundaries

- engine owns platform-independent game rules, world identity, coordinates,
  and procedural systems.
- Player-facing domain rules live in engine::game; world generation, site
  placement, and map rendering remain in engine::world.
- Keep related functionality in nested modules such as
  engine::world::generator; do not create a crate for every subsystem.
- Future crates should be introduced when ownership, compilation, reuse, or
  dependency boundaries make the split valuable. Avoid placeholder crates.

## World model

The world is an integer tile grid grouped into chunks and regions. A chunk
currently contains 64×64 tiles, and a region groups 32×32 chunks. These are
working conventions to benchmark, not permanent storage-format guarantees.
See chunks-and-regions.md for the data model and coordinate rules.

Generated content should be a pure function of explicit inputs:

    world seed + generator version + coordinates + parameters
                                  |
                           generated data

Independent generation systems should use stable, separately derived random
streams. A change to resource placement should not unexpectedly change
continent shapes or unrelated structures.

World sites are meaningful destinations layered over terrain. Site placement
consumes biome and water-aware candidates; it does not infer rivers from biome
names or mutate terrain. See world-sites.md for the current contract and
candidate-extraction boundary.

Use multiple scales and signals for terrain rather than treating one noise
function as a complete world generator. Candidate techniques include gradient
noise, fractal combinations, domain warping, cellular patterns, climate fields,
and drainage-based rivers. Select implementations through representative
benchmarks and deterministic tests; do not choose a library based on a single
headline speed claim.

## Persistence

Generated terrain should be reproducible and generated on demand. Persistence
should primarily capture player edits and non-regenerable state: construction,
depletion, ownership, discoveries, inventories, quests, and other gameplay
state.

A future region format should define versioning, checksums, compression, safe
writes, and recovery before it is treated as durable. Do not couple the domain
model to an unproven binary layout.

## Runtime and concurrency

The simulation should be event-driven and scheduled, not a global high-frequency
tick for every entity. Active locations can receive detailed simulation while
inactive locations use lazy or coarse-grained time updates.

Caches need explicit memory budgets, bounded work queues, dirty-state handling,
and safe eviction. Prefer immutable snapshots and narrow synchronization over
a single global world lock. Validate these constraints with measurements as the
runtime takes shape.

## Rendering

The world::rendering module provides bounded, deterministic biome-map
viewports and ASCII/PNG encoders. It is a presentation-only view over terrain
and climate fields; it does not define gameplay tiles or write files. See
world-rendering.md for output contracts and current limitations.

## Interaction and authority

Chat commands are an input protocol, not game logic. Parse them into typed
actions, validate them in the application/domain layer, and return structured
results that adapters can render for their platform. Player-facing interactions
select a current location, destination, or activity; they should not require
tile-by-tile movement.

The server owns authoritative state. Critical state changes need transaction
boundaries, idempotency, and version checks when persistence is introduced.

## Current implementation

The engine crate contains deterministic random streams, a noise abstraction,
a FastNoise Lite adapter, terrain and climate fields, biome classification,
D8 drainage, compact chunk tile data, sparse player overrides, negative-safe
region coordinate mapping, a bounded in-memory chunk cache, ASCII/PNG
biome-map rendering, and biome-aware site placement over supplied environment
candidates. See world-generation.md, world-sites.md, chunks-and-regions.md,
chunk-cache.md, and world-rendering.md for implementation details and known
limitations.
