# Biomes

**Status: Initial world-generation foundation.** ChatCraft currently classifies terrain into nine broad biome categories. These are generated environmental regions, not yet complete gameplay ecosystems with finalized materials, wildlife, weather, or resource tables.

## Current biome types

| Biome | Current meaning |
|---|---|
| Ocean | Low-elevation water region. |
| Beach | Transitional low-elevation coastal region. |
| Desert | Warm, comparatively dry land. |
| Grassland | Temperate or warm land with lower moisture. |
| Forest | Land with a higher moisture signal. |
| Taiga | Cold-region forest category. |
| Tundra | Colder land category. |
| Swamp | Warm, very moist, low-elevation land. |
| Mountain | High-elevation terrain. |

## How they are determined

Biome classification uses terrain elevation together with generated temperature and humidity signals. The current moisture value is a procedural proxy; it is not a physical rainfall or water-cycle simulation.

The thresholds and global sea-level calibration are provisional. These categories are useful for world generation and content placement, but should not yet be treated as final climate or ecological simulations.

## Gameplay impact

Biome and water context already constrain some generated site and structure candidates. A complete biome-specific gameplay layer is not implemented yet. Do not assume finalized biome-exclusive resource tables, wildlife, monsters, weather, seasons, survival effects, or crafting materials.

See the [Technical Wiki's world-generation reference](../../architecture/world-generation.md) for implementation details and limitations.
