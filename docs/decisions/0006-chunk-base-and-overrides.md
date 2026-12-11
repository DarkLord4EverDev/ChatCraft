# 0006: Separate chunk base data from player modifications

- Status: Accepted
- Date: 2026-12-11

## Context

Generated world content should be reproducible from the world seed, generator
version, coordinates, and parameters. Player construction and other edits must
survive regeneration without forcing every generated tile to be persisted.

The engine also needs a compact in-memory representation for tile data and a
stable coordinate hierarchy for future region-level work.

## Decision

Represent a chunk as 64×64 row-major tile positions. Store base tile IDs using
a per-chunk palette and packed palette indices. Keep player modifications in a
separate sparse override list. A modification equal to the base tile removes
the override.

Group chunks into regions of 32×32 chunks for coordinate locality. Use
Euclidean division and remainder for all negative-coordinate mapping, and
checked arithmetic for coordinate origins.

These dimensions and in-memory representations are initial engine choices,
not a durable storage-format contract. Region loading, persistence, caching,
compression, and tile catalog semantics are deferred.

## Consequences

- Generated/base tile data and player-authored changes have separate lifetimes.
- Palette storage adapts its index width to the number of distinct tile IDs.
- Region coordinates can be calculated without allocating or loading a region.
- A later storage design can choose a different encoding without changing
  world-coordinate semantics.
