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

SiteResourceCatalog and SiteResourceGenerator populate deposits according to
site kind using the site's stable identity and generator version.
SiteResources owns the mutable deposits for a specific WorldSite. Deposit IDs are unique within their owning
site; together, the site ID and deposit ID provide stable identity. Gathering
is only permitted while the character's discrete location matches that site.
The application must keep site state alive and persist depletion before
eviction or regeneration.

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
ChunkGameplayOverview now joins the generated site list with loaded
SiteResources and returns each site's activities and current deposit summaries
in one response. Unloaded resource state is distinct from a known empty list. NPCs, quests, services, events, and player-specific
availability can be added to this same projection without separate discovery
commands.

Player-facing APIs should address a site or current location by stable identity.
Travel is discrete between locations. Chunk and tile coordinates remain useful
for generation, maps, and internal placement, but ordinary gameplay selects a
destination or activity rather than walking individual tiles.

## Environment candidate extraction

SiteCandidateGenerator now derives candidate anchors from generated terrain,
climate, biome classification, and D8 drainage. It samples the requested chunk
on an 8-tile grid and evaluates water context using actual elevation, nearby
ocean classifications, and a one-chunk hydrology halo around the chunk.

DeepOcean is an elevation threshold within the Ocean biome. ShallowOcean is
used for shallower ocean samples and beaches adjacent to ocean. River context
comes from a local flow-accumulation mask and is associated with candidate
anchors within the configured search radius. The generator does not label
drainage sinks as lakes; Oasis placement remains unavailable until explicit
lake detection/generation exists.

The 3x3-chunk drainage window reduces edge artifacts but does not guarantee
continent-scale hydrological continuity. A later region-scale hydrology pass
should replace it before the world is treated as a seamless persistent map.
Candidate spacing, flow threshold, depth threshold, and search radius are
provisional and need distribution/performance measurements. Standard site
densities must be tuned against this candidate spacing.

Durable storage and richer site-specific simulation remain future layers.
