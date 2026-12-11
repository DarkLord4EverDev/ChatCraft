# Consolidated world-content overview

## Purpose

`WorldContentOverview` is the engine-owned, immutable projection of generated content in one chunk. It combines generated sites and structures that were evaluated against the same environment candidates. Consumers should request one overview rather than independently rebuilding catalog rules or interpreting raw per-tile output.

## Current API

The engine accepts a generated `WorldOverview` and the structure descriptors for the same chunk:

- `chunk()` identifies the owning chunk.
- `sites()` returns meaningful destinations with stable identities, categories, environments, and activities.
- `structures()` returns structure descriptors with stable identities, categories, anchors, biome/water context, and rectangular footprints.
- `activities()` returns the deduplicated activities available at sites in the chunk.

The constructor rejects structures whose anchor belongs to another chunk and canonicalizes structure ordering by row, column, and stable kind code.

## Generation flow

    world seed
       |
    terrain + climate + drainage
       |
    SiteCandidateGenerator
       |
    shared environment candidates
       +--------------------------+
       |                          |
    SiteGenerator            StructureGenerator
       |                          |
    WorldOverview            structure descriptors
       +------------+-------------+
                    |
           WorldContentOverview
                    |
            WASM / future adapters

The candidate generator is the source of biome and water context. Structure and site catalogs do not invent river, lake, cave, or ocean conditions.

## Mutable state boundary

This projection contains generated descriptors only. Resource depletion, site-owned deposits, ownership, construction damage, discoveries, NPC state, and player-specific availability remain in gameplay state. A later application-level response can join those loaded states with this projection while preserving the distinction between unknown/unloaded and known-empty state.

## Playground contract

The WASM adapter emits schema version 1 with chunk coordinates, full-resolution biome counts, site records, structure records, and deduplicated activities. Structure records include kind, category, anchor, footprint, biome, and water feature.

The browser should render these records generically. Unknown kinds should remain displayable through category and fallback labels. Adding a new catalog kind should not require a content-specific JavaScript branch.

## Current limitations

- Resource spawn summaries are not yet included in this generated projection; tile resources and mutable site deposits have different lifecycle semantics.
- Structure collision suppression remains local to each generated chunk. This overview validates ownership but does not solve cross-chunk footprint collisions.
- Structure footprints are descriptors, not tile-by-tile blueprints.
- The WASM JSON is a versioned adapter contract, not a persistence format.
