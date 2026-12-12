# Consolidated chunk content

**Status: Transitional.** The existing chunk content overview combines legacy site and structure descriptors. A new canonical `WorldLocationOverview` is available; callers have not yet migrated to it.

## What belongs in the overview

| Content | Included information |
|---|---|
| Chunk identity | World area represented by the summary |
| Sites | Stable identity, kind, category, position, environment and activities |
| Structures | Stable identity, kind, category, anchor, footprint and environment |
| Activities | Deduplicated activity categories available at sites |

The legacy overview contains generated descriptors. The canonical location overview instead exposes logical destinations and their components. Neither contains tile layouts nor implies every activity is playable.

## How the summary is assembled

    world identity
         |
    terrain + climate + drainage context
         |
    shared environment-qualified candidates
                     |
             location selection
                     |
             WorldLocation records
                     |
            WorldLocationOverview
                     |
              client adapters

The legacy site/structure join remains temporarily available while callers migrate.

The shared candidate set ensures site and structure selection use the same environmental context. A catalog must not invent a river, lake, cave or ocean condition that the world model has not actually established.

## Ownership and ordering

Every descriptor belongs to the chunk containing its anchor. The summary rejects records whose anchor belongs elsewhere and returns records in a canonical order. This makes repeated inspection stable and prevents duplicate ownership in adjacent chunk summaries.

Location spacing uses candidate data from a one-chunk halo and deterministic rank-based conflict decisions. The legacy structure footprint resolver remains chunk-local until that path is retired or replaced.

## Generated facts versus mutable state

The overview contains reproducible descriptors only. Resource depletion, site-owned deposits, ownership, construction, damage, discoveries, NPC state and player-specific availability belong to mutable gameplay state.

A higher-level response may join loaded mutable state with this summary. It must preserve the difference between unknown/unloaded and known-empty state.

## Client behavior

Clients should render the summary generically. Unknown kinds should remain visible through category and fallback labels. Adding a new catalog kind should not require a content-specific client branch when it fits the existing metadata contract.

The Playground still consumes the legacy versioned site/structure summary. Wiring it to `WorldLocationOverview` is a follow-up migration; the logical location model is independent of browser transport.

## Current limitations

- Resource spawn summaries are not yet included; generated resource placement and mutable site deposits have different lifecycle semantics.
- Structure collision suppression is still local to each generated chunk.
- Structure footprints are descriptors, not tile-by-tile blueprints.
- The client response is not a persistence format.
