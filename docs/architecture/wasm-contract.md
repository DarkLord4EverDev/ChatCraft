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
| Sites | Stable destinations, categories, positions and available activity descriptors |
| Structures | Stable kinds, categories, positions and occupied footprints |
| Resource summary | Resource kinds and representative locations, when available |
| Mutable-state markers | Distinguishes unknown/unloaded state from known-empty state |

The current response includes chunk coordinates, biome counts, generated sites, structures and deduplicated activities. Resource summaries and mutable player-state joins remain future integration work.

## Generic client rendering

A client should position markers from world coordinates and use a small set of categories or presentation hints for styling. Inspection panels should display the metadata supplied by the response.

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

Resource spawn summaries and mutable site-owned deposit state are not yet part of the chunk inspection response. Unknown/unloaded mutable state must not be represented as known-empty. The published Playground is one client implementation, not the required architecture for other clients.
