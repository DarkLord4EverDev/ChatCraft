# Client inspection contract

**Status: Implemented foundation.** The World Playground currently requests rendered chunks and consolidated chunk summaries through a browser adapter. The same logical contract can be implemented by a web API, desktop client, chat interface or another runtime.

## Responsibility boundary

The world engine owns generation and game meaning. An adapter translates requests and results between the engine and a client protocol. The client owns interaction and presentation.

Clients must not duplicate terrain, climate, biome, site, resource or structure placement rules. They may format and cache returned information, but cached generated facts are not mutable player state.

## Chunk inspection response

The target response is one bounded summary for a requested chunk, rather than a verbose list of every tile:

| Field | Purpose |
|---|---|
| Schema version | Identifies the response shape and interpretation rules |
| Chunk identity | Identifies the world area being inspected |
| Biome distribution | Summarizes the generated environment |
| Locations | Stable identity, kind, category, position, logical footprint, environment, components and activities |
| Resource summary | Resource kinds and representative locations, when available |
| Mutable-state markers | Distinguishes unknown/unloaded state from known-empty state |

Schema version 2 returns chunk coordinates, biome counts, canonical locations and deduplicated activities. A location is a logical destination; its footprint is metadata for future spatial ownership, not a rendered building. Separate site and structure collections are no longer part of the Playground inspection response. Resource summaries and mutable player-state joins remain future integration work.

## Generic client rendering

A client should position one point marker per location from its world coordinates and use the supplied category for restrained styling. It must not draw the logical footprint as a building or infer visual layouts. Inspection panels should display the kind, category, environmental context, components and activities supplied by the response.

Unknown future kinds must remain displayable through a generic fallback marker and label. Adding a new catalog entry should not require a content-specific branch in every client.

The client may request one chunk at a time, cache immutable results and discard stale responses. It should bound caches and avoid scanning large areas for expensive details that the user has not requested.

## Compatibility

The response schema version and world-generator versions solve different problems:

- **Schema version** changes when clients must interpret a different response shape.
- **Generator version** changes when reproducible world content changes.

A schema migration must preserve the meaning of existing fields or provide an explicit compatibility path. Generator changes need their own world compatibility and migration policy.

## Validation

A compatible adapter should test serialization shape, stable identities, empty and unknown categories, negative and large coordinates, aggregation, stale responses and generic fallback rendering.

## Current limitations

Resource spawn summaries and mutable location-owned state are not yet part of the chunk inspection response. Candidate data for the location spacing halo is currently assembled by the WASM adapter from each owning chunk; a reusable engine-level halo API remains future work. Unknown/unloaded mutable state must not be represented as known-empty. The published Playground is one client implementation, not the required architecture for other clients.
