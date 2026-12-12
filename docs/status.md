# Project status

**Snapshot: 2026-12-13.** Update this page when milestones land. Roadmap entries are not evidence of implementation.

| System | Status | Boundary / limitation |
|---|---|---|
| Rust engine | Implemented foundation | One platform-independent engine crate; no production server |
| Noise and terrain | Implemented foundation | Multi-scale prototype; coordinate precision and calibration remain |
| Climate and biomes | Partial | Nine initial classes; moisture proxy and provisional thresholds |
| Drainage | Partial | Deterministic local D8 routing; no lakes or continent-scale continuity |
| Chunks and regions | Partial persistence foundation | 64×64 tiles; 32×32 chunk regions; versioned sparse tile-override snapshots; filesystem adapter and mutable gameplay persistence remain |
| Chunk cache | Partial | Bounded LRU with dirty/pinned protections; async load suppression remains |
| Map rendering | Implemented foundation | Biome map/PNG; renderer is not gameplay state |
| Resources | Partial | Deterministic spawn descriptors and site-owned runtime deposits; persistence absent |
| World locations | Initial implementation | Unified deterministic catalog, logical components, stable IDs, footprint and one-chunk spacing halo; not yet wired into the existing Playground/content overview |
| Legacy sites and structures | Transitional | Existing independent catalogs and descriptors remain for compatibility; destination concepts are being migrated into WorldLocation |
| Consolidated world content | Transitional | Existing overview still joins legacy sites and structures; canonical WorldLocationOverview is available but not yet the consumer-facing path |
| Gameplay | Early foundations | Character locations, inventory and atomic gathering; no crafting/combat/quests |
| Playground | Implemented foundation | Rust/WASM chunk viewer; generic site and structure overlays; resource/runtime-state overlays remain outstanding |

## Known limitations

- Sea level and biome distribution need calibration.
- Drainage is a local grid primitive; lakes and continent-scale river continuity are absent.
- Resource placement is not fully conditioned on elevation, caves, or structures.
- Location catalog density and spacing values are provisional; biome and water are the only suitability facts consumed by the initial location generator.
- World locations describe logical purpose and components only; no buildings, roads, rooms, visual layouts or terrain edits are generated.
- Tile overrides now have a versioned, checksummed region snapshot format; filesystem durability, migration tooling, resource depletion, and other mutable gameplay state still need persistence.
- The Playground still consumes the legacy site/structure collections; migration to unified location summaries and resource/runtime-state integration remain outstanding.
- No performance improvement should be claimed without reproducible measurements.

## Authority

Use current code, tests, and accepted ADRs. A feature described only in [the roadmap](roadmap.md) is planned, not implemented.
