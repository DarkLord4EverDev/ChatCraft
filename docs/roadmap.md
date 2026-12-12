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
**Partial.** Engine-owned biome map generation and PNG rendering. Elevation, hydrology, resource, and gameplay overlays need stable inspection APIs; canonical location inspection is now available.

## M4.5 — World Playground
**Implemented foundation; integration expanding.** GitHub Pages viewer backed by Rust compiled to WASM. Chunk navigation, pan/zoom, worker generation, caching, and shareable state exist.

## M4.6 — Unified world locations
**In progress.** A canonical `WorldLocation` model and deterministic location catalog/generator now exist. Locations describe destinations and logical components without requiring visual structures. The old site and structure catalogs remain during migration.

Remaining work:
- Extract the Playground adapter's owning-chunk candidate-halo assembly into a reusable engine-level sampler, retaining bounded caching.
- Expand suitability beyond biome/water to elevation, slope, resources and regional relationships as those fields become authoritative.
- Migrate gameplay and resource ownership to location IDs and location summaries; the Playground's location-summary migration is implemented.
- Classify old structure kinds as locations, location-owned structures, or standalone features; remove duplicate destination catalogs after callers migrate.
- Add large-area distribution and cross-chunk determinism tests for the integrated halo path.

## M4.7 — Regional hydrology and water features
**Partial foundation.** Climate-weighted runoff, deterministic upstream accumulation, and regional river/lake/wetland/dry-basin classification now feed the Playground water overlay.

Remaining work:
- Replace finite-window outlets with region-to-region flow transfer and connected catchments.
- Resolve closed basins, spill points, lake levels and shorelines at basin scale.
- Calibrate water availability and feature thresholds across many seeds and large areas.
- Add river order/width and coastal delta/estuary features after connectivity is authoritative.
- Adapt drainage adjacency to finite wraparound planet topology.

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
