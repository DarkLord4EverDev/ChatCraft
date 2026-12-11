# World sites

A world site is a meaningful destination with a consolidated set of gameplay
activities. Sites include built structures (villages, harbors, mineshafts),
natural locations (river fishing grounds, hunting grounds, oases), and special
locations (ocean monuments, ruins, dungeons). A site is not an individual
resource object or a tile-by-tile interaction target.

## Placement pipeline

    terrain + climate -> biome samples
    elevation drainage -> river/lake/ocean context
    sampled environment -> site candidates
    site catalog + world seed + candidates -> generated sites
    generated sites + saved changes -> location overview

Candidates are internal placement anchors, not player movement destinations.
Their biome and water feature must come from actual world-generation data.
River fishing grounds require a River feature; ocean monuments require
DeepOcean. A biome label alone cannot establish that a river or deep ocean
exists.

SiteGenerator is deterministic for a fixed seed, catalog, placement version,
and candidate set. It sorts candidates, rejects duplicate or out-of-chunk
anchors, and chooses at most one site per candidate. Explicit rule priority
resolves overlapping eligible kinds. Independent hashing avoids a shared
random stream whose results depend on request order.

## Identity and state

WorldSiteId is a structured identity containing world seed, site kind, and
absolute anchor coordinate. It is not a display name and does not rely on a
hash as its sole identity. Two sites of the same kind at different coordinates
are distinct. Regeneration at the same seed and anchor reproduces the identity.

WorldSite is an immutable generated descriptor. Mutable reserves, depletion,
NPC rosters, quests, loot, threats, construction condition, ownership,
discoveries, and events belong in persistent gameplay state layered over it.
Generator-version migrations that move sites will need an explicit migration
or alias policy for live worlds.

## Initial catalog

The standard catalog is a starting content vocabulary and provisional rarity
set: villages, river fishing grounds, ocean monuments, shipwrecks, harbors,
lighthouses, mineshafts, mining camps, hunting grounds, ranger camps, ancient
groves, desert temples, oases, swamp huts, mountain passes, caves, ruins, and
dungeons.

Each rule declares eligible biomes, required water context, placement density,
overlap priority, category, and activity kinds. The catalog is intentionally
small and not yet a complete content/balance specification.

## Consolidated player interaction

WorldOverview represents the generated sites in one chunk and exposes both
the complete site list and a deduplicated set of activities available there.
Each site's own activity list remains available for choosing a destination.
A future application response can add site-owned resource summaries, NPCs,
quests, services, events, and player-specific availability without requiring
the player to issue separate discovery commands for every object.

Player-facing APIs should address a site or current location by stable identity
and return a consolidated overview of activities and relevant state. Travel is
discrete between locations. Chunk and tile coordinates remain useful for
generation, maps, and internal placement, but ordinary gameplay should select
a destination or activity rather than walk individual tiles.

The current tile-based gathering API is transitional and should not be expanded
for new player-facing features. Resource deposits will move under site/location
state in a follow-up change.

## Integration boundary

Candidate extraction from generated terrain and hydrology is not wired yet.
Callers currently supply candidates annotated with real biome and water
context. Standard densities are provisional. WaterFeature is input data, not a
hydrology solver. Persistent mutable site state and durable storage are future
layers.
