# Decision 0012: deterministic resource placement boundary

## Status

Accepted

## Context

Gathering now operates on finite gameplay `ResourceNode` values, but those
values are not connected to generated world coordinates. Putting mutable
nodes directly into generated chunks would mix reproducible base-world output
with player-authored depletion state. Making world generation depend on the
gameplay item catalog would also couple procedural systems to content rules.

## Decision

- Add a world-owned resource placement generator that emits immutable spawn
  descriptors at absolute tile coordinates.
- Identify resource content with `ResourceKindId`; the application maps this
  to gameplay `ItemId` and constructs runtime `ResourceNode` values.
- Derive placement, quantity, and spawn identity from the world seed, stable
  subsystem domain, resource kind, and absolute coordinates. Do not consume a
  shared sequential random stream.
- Version the placement algorithm explicitly.
- Keep depletion, regeneration, permissions, and persistence outside generated
  chunk data.

## Consequences

Chunk placement is deterministic regardless of request order and does not
change terrain or climate random streams. Resource descriptors can be
regenerated on demand while mutable player state is tracked separately.

The initial rules are intentionally generic: density, unit bounds, and yield
are supplied by configuration. Biome/elevation constraints, clustering,
persistence, and content balance remain future work.
