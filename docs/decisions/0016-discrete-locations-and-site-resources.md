# Decision 0016: discrete character locations and site-owned resources

## Status

Accepted

## Context

WorldSite and WorldOverview provide meaningful destinations and consolidated
chunk activity summaries. The character model still treats tile coordinates
as its primary world position, and runtime resource depletion is owned by a
chunk with tile-based gathering. New gameplay should select sites and
interact with site-owned deposits by stable identity.

## Decision

- Character owns a discrete CharacterLocation: either a chunk location or a
  specific WorldSite. New characters begin at Chunk(0, 0).
- Travel validation and costs remain application/gameplay rules; the engine
  location setter records a destination after those rules have been applied.
- SiteResources owns the mutable deposits belonging to one WorldSite.
- Deposit IDs are unique within a site; the pair of WorldSiteId and
  ResourceNodeId is the complete identity.
- SiteResources verifies that the character is currently at the owning site
  before invoking the existing all-or-nothing inventory/depletion operation.
- Tile position and range APIs remain transitional spatial primitives and
  must not be extended as the player-facing movement or gathering model.
- Site resource state must be retained while active and persisted before
  eviction or regeneration. Persistence remains outside the engine domain.

## Consequences

The engine now has a discrete location model and site-owned resource runtime
state, but procedural resource population by site kind is not yet wired.
Terrain/hydrology candidate extraction and site-specific deposits remain
separate follow-up work.
