# Development roadmap

Milestones describe dependency order, not guaranteed delivery dates.

## M0 — Engine foundation
**Implemented foundation.** Rust workspace, core types, coordinate conventions, deterministic noise abstraction, CI, and initial workload probes.

## M1 — Terrain, climate, and biomes
**Implemented foundation; tuning remains.** Multi-scale terrain prototype, independent climate fields, biome classification, deterministic tests. Sea-level calibration and distribution validation remain.

## M2 — Chunks and regions
**Partial persistence foundation.** Compact chunk storage, sparse player overrides, negative-safe region grouping, and a versioned binary snapshot for sparse tile overrides. Filesystem durability and mutable gameplay-state persistence remain.

## M3 — Runtime memory management
**Partial.** Bounded LRU cache with dirty and pinned-state protections. Async generation, duplicate-load suppression, and broader concurrency validation remain.

## M4 — World rendering
**Partial.** Engine-owned biome map generation and PNG rendering. Elevation, hydrology, resource, structure, and gameplay overlays need stable inspection APIs.

## M4.5 — World Playground
**Implemented foundation; integration expanding.** GitHub Pages viewer backed by Rust compiled to WASM. Chunk navigation, pan/zoom, worker generation, caching, and shareable state exist.

## M4.6 — World content catalog and inspection
**In progress.** Unify sites, structures, resources, and future points of interest behind engine-owned descriptors and a consolidated per-chunk overview. The frontend should render generic records rather than contain per-kind rules.

Expected work:
- Stable IDs, categories, metadata, footprints, and presentation hints.
- Separate generated descriptors from mutable player state.
- Deterministic placement across request order and chunk boundaries.
- One chunk inspection projection with grouped summaries and locations.
- Thin WASM serialization and generic browser renderers.

## M5 — Sandbox gameplay
**Planned expansion.** Gathering and inventory foundations exist. Add crafting, building/destruction, player-owned modifications, tools, progression, and durable transitions.

## M6 — RPG and multiplayer
**Planned.** Turn-based combat, NPCs, quests, personal territories, shared persistent world, trading, and guilds. Authority and persistence precede production multiplayer.

## M7 — Production
**Planned.** API/chat adapters, durable storage, migrations, load testing, deployment, observability, backups, abuse prevention, and recovery.

## Cross-cutting requirements

- Version deterministic generators and content placement.
- Persist non-regenerable state, not every generated base tile.
- Make critical state changes transactional and idempotent.
- Keep expensive generation asynchronous and bounded.
- Test negative coordinates, overflow, generation order, boundaries, and concurrency.
- Update technical docs and ADRs with architectural changes.
