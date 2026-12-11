# Architecture

## Current shape

ChatCraft is a modular Rust monolith with one engine crate and domain-oriented
modules. Add another crate only when independent compilation, reuse, ownership,
or a dependency boundary provides a concrete benefit.

The dependency direction remains inward:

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
- Player-facing rules live in engine::game; generation, site placement, and
  map rendering live in engine::world.
- Keep related functionality in nested modules; do not create a crate for each
  subsystem. Avoid placeholder crates.

## World model

The world is an integer tile grid grouped into chunks and regions. A chunk
currently contains 64x64 tiles, and a region groups 32x32 chunks. These are
internal generation and spatial conventions, not the player movement model.
See chunks-and-regions.md and world-sites.md.

Generated content is a pure function of explicit inputs: world seed, generator
version, coordinates, and parameters. Independent systems use stable,
separately derived random streams.

World sites are meaningful destinations layered over terrain. The site
generator consumes biome and water-aware candidates; it does not infer rivers
from biome names or mutate terrain. Candidate extraction from generated
terrain/hydrology remains an integration task.

## Persistence and runtime

Persist player edits and non-regenerable state: construction, depletion,
ownership, discoveries, inventories, quests, and events. Generated terrain is
reproducible and generated on demand. Define versioning, checksums, compression,
safe writes, and recovery before committing to a durable region format.

Use event-driven simulation rather than a global high-frequency tick. Caches
need explicit memory budgets, bounded work queues, dirty-state handling, and
safe eviction. Prefer immutable snapshots and narrow synchronization over a
single global world lock.

## Interaction and authority

Chat commands are an input protocol, not game logic. Parse them into typed
actions, validate them in the application/domain layer, and return structured
results. Player-facing interaction selects a current location, destination,
or activity; it does not require tile-by-tile movement. The server owns
authoritative state. Critical changes need transactions, idempotency, and
version checks when persistence is introduced.

## Rendering

world::rendering provides bounded deterministic biome-map viewports and
ASCII/PNG encoders. It is a presentation-only view over terrain and climate.
See world-rendering.md.

## Current implementation

The engine contains deterministic noise, terrain, climate, biome and D8
drainage systems; compact chunks and regions; a bounded cache; map rendering;
and biome-aware site placement over caller-supplied environment candidates.
See world-generation.md, world-sites.md, chunks-and-regions.md, and
chunk-cache.md.
