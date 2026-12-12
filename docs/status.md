# Project status

**Snapshot: 2026-12-13.** Update this page when milestones land. Roadmap entries are not evidence of implementation.

| System | Status | Boundary / limitation |
|---|---|---|
| Rust engine | Implemented foundation | One platform-independent engine crate; no production server |
| Noise and terrain | Implemented foundation | Multi-scale prototype; coordinate precision and calibration remain |
| Climate and biomes | Partial | Nine initial classes; moisture proxy and provisional thresholds |
| Drainage and water features | Partial | Deterministic D8 routing with explicit ocean outlets, closed regional sinks, climate-weighted runoff, ocean outlets, closed regional sinks and river/lake/wetland/dry-basin classification; no region-to-region flow transfer or continent-scale continuity |
| Chunks and regions | Partial persistence foundation | 64×64 tiles; 32×32 chunk regions; versioned sparse tile-override snapshots; filesystem adapter and mutable gameplay persistence remain |
| Chunk cache | Partial | Bounded LRU with dirty/pinned protections; async load suppression remains |
| Map rendering | Implemented foundation | Biome map/PNG; renderer is not gameplay state |
| Resources | Partial | Deterministic spawn descriptors and site-owned runtime deposits; persistence absent |
| World locations | Initial integrated path | Unified deterministic catalog, logical components, stable IDs and one-chunk spacing; Playground WASM returns canonical location summaries using owning-chunk candidates from a 3×3 neighborhood; suitability remains biome/water-only |
| Legacy sites and structures | Transitional | Existing catalogs and APIs remain for compatibility and candidate-environment types; the Playground no longer presents them as separate destination layers |
| Consolidated world content | Transitional | Legacy overview remains for compatibility; the Playground consumes canonical WorldLocationOverview directly |
| Gameplay | Early foundations | Character locations, inventory and atomic gathering; no crafting/combat/quests |
| Playground | Implemented foundation | Rust/WASM chunk viewer; unified logical-location overlay, biome borders and regional water-feature rendering; no building layouts or resource/runtime-state overlays |

## Known limitations

- Sea level and biome distribution need calibration.
- Hydrology uses ocean cells as outlets and a lowest-elevation terminal sink when a region has no ocean. The regional sink can still be an artifact of the analysis window; catchment flow is not transferred between regions, and lakes are classifications rather than complete surfaces or shorelines.
- Humidity is a water-availability proxy, not a physical precipitation, evaporation or water-budget model.
- Resource placement is not fully conditioned on elevation, caves, or structures.
- Location catalog density and spacing values are provisional; biome and water are the only suitability facts consumed by the initial location generator.
- World locations describe logical purpose and components only; no buildings, roads, rooms, visual layouts or terrain edits are generated.
- Tile overrides now have a versioned, checksummed region snapshot format; filesystem durability, migration tooling, resource depletion, and other mutable gameplay state still need persistence.
- The Playground consumes unified location summaries. Gameplay/resource ownership migration and resource/runtime-state overlays remain outstanding.
- No performance improvement should be claimed without reproducible measurements.

## Authority

Use current code, tests, and accepted ADRs. A feature described only in [the roadmap](roadmap.md) is planned, not implemented.
