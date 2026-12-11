# World sites

**Status: Generated destination foundation.** World sites are discrete places that give players meaningful destinations and group activities at a location. They are distinct from the individual terrain tiles used internally by the engine.

## Current site catalog

| Site | Intended identity |
|---|---|
| Village | A built settlement and potential social destination. |
| Fishing Ground | A natural fishing destination. |
| Ocean Monument | A special ocean destination. |
| Shipwreck | A maritime exploration or salvage destination. |
| Harbor | A built maritime destination. |
| Lighthouse | A coastal landmark. |
| Mineshaft | An underground mining destination. |
| Mining Camp | An industrial mining destination. |
| Hunting Ground | A natural hunting destination. |
| Ranger Camp | A wilderness outpost. |
| Ancient Grove | A natural or historic landmark. |
| Desert Temple | A desert landmark. |
| Oasis | A desert water destination. |
| Swamp Hut | A swamp structure destination. |
| Mountain Pass | A route through mountainous terrain. |
| Cave | An underground exploration destination. |
| Ruins | An exploration destination. |
| Dungeon | A dungeon destination. |

The catalog describes generated site kinds; it does not mean every site already has its full quest, NPC, loot, combat, or service content.

## Activities

The engine currently defines these activity categories: Fish, Mine, Explore, Trade, Craft, Quest, Rest, Hunt, Gather, Fight, Salvage, Dive, Farm, Travel, and Loot.

These are activity descriptors, not a guarantee that every activity has a complete player-facing interaction. Availability depends on the generated site and its configured rules.

## Finding and visiting sites

The world is generated deterministically from a world seed and coordinates. Site identities are stable generated identifiers. Player-facing location is designed around discrete destinations rather than requiring players to navigate every tile.

A complete travel interface, site services, NPC schedules, quests, and persistent site ownership are not yet implemented.

See the [Technical Wiki's world-sites reference](../../architecture/world-sites.md).
