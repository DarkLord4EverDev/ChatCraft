# Consolidated chunk content

**Status: Implemented foundation.** A chunk content overview combines generated destinations and structures into one canonical, immutable summary. Clients should consume this summary instead of independently reproducing placement rules or assembling separate per-kind queries.

## What belongs in the overview

| Content | Included information |
|---|---|
| Chunk identity | World area represented by the summary |
| Sites | Stable identity, kind, category, position, environment and activities |
| Structures | Stable identity, kind, category, anchor, footprint and environment |
| Activities | Deduplicated activity categories available at sites |

The overview contains generated descriptors. It does not contain every tile, nor does it imply that every listed activity is fully playable.

## How the summary is assembled

    world identity
         |
    terrain + climate + drainage context
         |
    shared environment-qualified candidates
         +-----------------------+
         |                       |
    site selection          structure selection
         |                       |
    site descriptors        structure descriptors
         +-----------+-----------+
                     |
             chunk content summary
                     |
              client adapters

The shared candidate set ensures site and structure selection use the same environmental context. A catalog must not invent a river, lake, cave or ocean condition that the world model has not actually established.

## Ownership and ordering

Every descriptor belongs to the chunk containing its anchor. The summary rejects records whose anchor belongs elsewhere and returns records in a canonical order. This makes repeated inspection stable and prevents duplicate ownership in adjacent chunk summaries.

This ownership rule does not solve overlapping footprints anchored in neighboring chunks. Cross-chunk collision resolution remains a separate placement requirement.

## Generated facts versus mutable state

The overview contains reproducible descriptors only. Resource depletion, site-owned deposits, ownership, construction, damage, discoveries, NPC state and player-specific availability belong to mutable gameplay state.

A higher-level response may join loaded mutable state with this summary. It must preserve the difference between unknown/unloaded and known-empty state.

## Client behavior

Clients should render the summary generically. Unknown kinds should remain visible through category and fallback labels. Adding a new catalog kind should not require a content-specific client branch when it fits the existing metadata contract.

The current Playground receives versioned chunk summaries through a browser adapter. That transport is replaceable; the logical summary is the stable concept.

## Current limitations

- Resource spawn summaries are not yet included; generated resource placement and mutable site deposits have different lifecycle semantics.
- Structure collision suppression is still local to each generated chunk.
- Structure footprints are descriptors, not tile-by-tile blueprints.
- The client response is not a persistence format.
