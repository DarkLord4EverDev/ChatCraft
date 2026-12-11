# World sites and destinations

**Status: Partial implementation.** ChatCraft has deterministic site catalogs, environment-qualified candidates, stable identities and consolidated destination summaries. Many site activities are descriptors rather than complete playable systems.

## Purpose

A world site is a meaningful destination grouping related activities: settlements, harbors, fishing grounds, mining locations, ruins and dungeons. Sites provide a player-facing layer over a large generated landscape. A site is not an individual resource node or tile-by-tile movement target.

## Candidate and selection model

Site placement has two stages: candidate extraction identifies positions where the actual environment satisfies basic conditions; catalog selection decides which site kind belongs at an eligible candidate.

A candidate carries environmental facts such as biome and verified water context. A river fishing ground requires a river feature; an ocean monument requires deep-ocean context. A biome label alone cannot establish either fact.

The current candidate process samples terrain, climate, biome classification and local drainage. It uses regular spatial sampling and neighboring hydrology context. Candidate spacing, thresholds and search radius remain provisional.

## Deterministic placement

For fixed world identity, catalog version and candidate set:
1. Sort candidates by absolute position using stable ordering.
2. Reject duplicates and anchors outside the requested ownership area.
3. Find rules whose environmental requirements are satisfied.
4. Resolve competing rules by explicit priority and stable kind identifier.
5. Evaluate rarity with an independent deterministic decision.
6. Emit permitted site records.

The result must not depend on chunk request order or candidate enumeration order.

## Identity and mutable state

A site identity is based on world identity, site kind and absolute anchor, not display name. The generated descriptor is stable world content. Mutable reserves, NPCs, quests, loot, threats, condition, ownership, discoveries and events belong to saved gameplay state layered over it.

If a generator revision moves or removes a site, persistent player state needs an explicit migration or alias policy.

## Activities and summaries

A site can advertise activity categories. These describe possible interactions; they do not guarantee every activity is playable.

A chunk summary combines generated sites, activities and structures. A gameplay summary may additionally join loaded mutable state such as deposit reserves. Unknown or unloaded state must remain distinguishable from known-empty state.

Current limitations: candidate density and environmental thresholds need calibration; local drainage is not continent-scale hydrology; lake-dependent oasis placement awaits explicit lake rules; NPCs, quests, services, events and player-specific availability are incomplete; durable site-state persistence and generator-version migration are not implemented.
