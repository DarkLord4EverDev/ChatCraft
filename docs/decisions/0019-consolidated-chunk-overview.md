# Decision 0019: consolidated chunk gameplay overview

## Status

Accepted

## Context

WorldOverview lists generated sites and the activities available in a chunk.
SiteResources owns the loaded mutable deposits for each site. An application
should not have to make separate discovery queries to show a player the
destinations, activities, and current resources available at their location.

## Decision

- Add ChunkGameplayOverview as a read-only projection joining WorldOverview
  with loaded SiteResources.
- Include every generated site, its typed activities, and summaries of its
  current resource deposits in one chunk-level response.
- Expose a deduplicated set of activities available somewhere in the chunk.
- Represent missing SiteResources as unloaded/unknown, distinct from a known
  empty deposit list.
- Reject duplicate resource state and state belonging to a site outside the
  supplied WorldOverview.
- Keep mutable SiteResources ownership and persistence outside the projection.
  Building an overview must never regenerate or reset depleted resources.

## Consequences

Chat/platform adapters can render one consolidated location response. The
projection can later include NPCs, quests, services, events, and player-specific
availability without changing the world-generation model.
