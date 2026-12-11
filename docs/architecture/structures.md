# World structures

## Status

**Partial implementation.** `engine/src/world/structures.rs` defines structure kinds, categories, footprints, rules, a standard catalog, deterministic placement, generated descriptors, and stable IDs. It is not a building or blueprint system.

## Current catalog

The 26 kinds are grouped as follows:

- Settlements: village, hamlet, farmstead, ranch, fishing village, oasis settlement.
- Industry: lumber camp, mining camp, quarry.
- Maritime: harbor, lighthouse, shipwreck, underwater ruins, river dock, bridge.
- Wilderness: ranger outpost, watchtower, swamp hut, cave entrance, river fishing camp.
- Landmarks: mountain fortress, desert temple, ancient ruins, ancient grove shrine, ocean monument.
- Dungeons: dungeon entrance.

Rules include category, biome/water requirements, placement configuration, priority, and footprint. These are initial content rules, not a balanced final distribution.

## Determinism and placement

Generation consumes explicit world identity and candidate inputs. Candidate ordering and rarity decisions are deterministic; IDs derive from stable world inputs rather than display names. Validation and tests cover repeatability, biome/water gating, duplicate candidates, footprints, and chunk membership.

Overlap suppression is currently local to the generated chunk. It does not guarantee that a large structure anchored near a chunk edge cannot overlap a structure anchored in an adjacent chunk. A neighborhood-aware canonical placement pass is required before large footprints are globally collision-safe.

## Environment constraints

Structures must require real generated context. River structures need river context; ocean monuments need deep-ocean classification; cave entrances must wait for cave topology. Oasis settlement is catalogued but cannot be placed until lake/oasis water context exists. Do not invent terrain features just to display catalog entries.

## Not implemented

- Tile-by-tile blueprints, rooms, doors, walls, floors, roofs, and components.
- Terrain modification and foundations.
- NPCs, loot, services, quests, ownership, or player construction.
- Global cross-chunk ownership and collision resolution.
- Durable player modifications.

## Playground integration

Structures are now included in the versioned WorldContentOverview returned by the WASM chunk inspector. The Playground renders footprints using generic category styling; it does not enumerate individual structure kinds. Markers are populated for chunks the user inspects, avoiding an expensive scan of every visible chunk. Adding a catalog entry that uses an existing category and footprint contract requires no content-specific frontend change.
