# Structures

**Status: Generated structure descriptors.** The engine has a deterministic catalog of 26 structure kinds, with biome and water requirements, categories, placement rules, and footprints. These are generated world-content records, not yet complete explorable buildings.

## Settlements

- Village
- Hamlet
- Farmstead
- Ranch
- Fishing Village
- Oasis Settlement

## Industry

- Lumber Camp
- Mining Camp
- Quarry

## Maritime

- Harbor
- Lighthouse
- Shipwreck
- Underwater Ruins
- River Dock
- Bridge

## Wilderness

- Ranger Outpost
- Watchtower
- Swamp Hut
- Cave Entrance
- River Fishing Camp

## Landmarks

- Mountain Fortress
- Desert Temple
- Ancient Ruins
- Ancient Grove Shrine
- Ocean Monument

## Dungeons

- Dungeon Entrance

## What a generated structure currently contains

A structure descriptor identifies its kind and category, world position, footprint, and environmental context. Placement is deterministic for a fixed generator version, seed, and candidate inputs.

The Playground can display structure footprints and inspect their metadata. It discovers structures when a chunk is inspected rather than scanning every visible chunk.

## What is not implemented yet

Structure descriptors do not currently provide complete building layouts. Rooms, doors, walls, floors, roofs, furniture, NPCs, loot, quests, ownership, damage, and player construction are not part of the current structure system. Cross-chunk collision resolution is also incomplete.

The structure list is a catalog of supported generated kinds, not a promise that each one is fully built or populated in-game.

See the [Technical Wiki's structure reference](../../architecture/structures.md).
