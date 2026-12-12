# World locations

**Status: Initial unified generator added; legacy site/structure integration remains in transition.**

## Model

A `WorldLocation` is a meaningful destination or geographical feature in the 2D world. Examples include settlements, harbors, fishing grounds, ruins, caves and dungeons. It is not a building, tile layout, renderer object or generic entity.

Each generated location contains:

- A stable identity derived from world seed, location kind and absolute anchor.
- A canonical location kind and broad gameplay category.
- Its sampled biome and water context.
- A logical 2D footprint.
- Available activity descriptors.
- Logical components such as residential, agriculture, trade, fishing, storage, exploration or defense.

Components describe what the place is for. They do not create buildings, roads, rooms, furniture, NPCs or visual assets. Natural locations can have no constructed structures at all.

## Generation

The first unified generator uses a validated `LocationCatalog` and deterministic `LocationGenerator`:

1. Environment candidates are sampled from generated terrain and hydrology.
2. Catalog rules filter candidates by biome and verified water feature.
3. Density decisions use a versioned hash of world seed, absolute position and stable location kind.
4. Priority resolves competing kinds at the same candidate.
5. A deterministic rank resolves minimum-spacing conflicts.
6. Only locations anchored in the requested chunk are returned.

The generator accepts candidates from the requested chunk and its one-chunk halo. Halo candidates participate in spacing decisions but are not emitted by the requested chunk. This is necessary so a location near a chunk edge is not independently accepted by both chunks. The candidate set must be complete and identical for neighboring chunk requests.

Spacing conflicts are decided against all better-ranked proposals in the local neighborhood, rather than only previously accepted proposals. This avoids transitive conflict chains making a distant candidate outside the halo affect the answer. Stable position and kind fields break hash-rank ties.

## Logical composition

`LocationComponent` is a semantic description, not a blueprint. A village might declare residential, trade, agriculture, crafting and rest components. A harbor might declare trade, fishing, storage and travel. A forest grove might declare gathering, recreation and worship.

Later gameplay systems can attach typed, location-owned content to these components. Mutable condition, ownership, discoveries, inventories, depletion, NPC state and other player changes remain outside immutable generated descriptors.

## Boundaries

- The current environment candidate contains biome and water context; slope, elevation suitability, resource access and regional relationships are not yet evaluated by the location generator.
- Standard catalog density and spacing values are initial tuning values, not balanced world-generation parameters.
- The one-chunk candidate halo is an explicit input contract. A shared efficient halo sampler and full engine integration are follow-up work.
- Existing `sites.rs`, `structures.rs` and `WorldContentOverview` remain for compatibility during migration. They are not yet removed or silently reinterpreted by this first step.
- No visual composition or building assembly is performed.

## Migration direction

The unified location catalog is intended to become the canonical destination layer. Existing site and structure kinds should be classified as either locations or future location-owned structures/components. Duplicate destination concepts must not remain independently generated. Once callers migrate, the legacy site/structure catalogs and the old combined overview can be retired in a separately tested change.

The generator version and stable kind codes are part of deterministic identity. Any future change that moves or removes generated locations needs an explicit compatibility and saved-state migration policy.
