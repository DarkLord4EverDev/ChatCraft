# Decision 0013: runtime resource chunks

## Status

Accepted

## Context

Procedural resource placement produces immutable spawn descriptors, while
gathering operates on mutable gameplay ResourceNode values. The engine needs a
small integration boundary that resolves generated resource kinds to item
definitions and supports gathering at real world coordinates.

## Decision

- Keep generated placement in engine::world, independent of gameplay.
- Add a gameplay-side ResourceItemMap from ResourceKindId to ItemId.
- Add ResourceChunk as the runtime owner of resource nodes for one chunk.
- Resolve a deposit by absolute tile coordinate and resource kind, then reuse
  Character::gather for the all-or-nothing inventory/depletion transition.
- Leave chunk caching, persistence, reach, tools, permissions, and cooldowns
  to the application or later gameplay systems.

## Consequences

The world generator remains independent of the item catalog. Runtime
depletion is preserved while the application retains the ResourceChunk value.
Reconstructing a chunk from generation resets depletion, so persistence must
restore saved state before a reloaded chunk becomes interactive.
