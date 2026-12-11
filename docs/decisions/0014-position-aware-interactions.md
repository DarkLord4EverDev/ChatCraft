# Decision 0014: position-aware resource interactions

## Status

Superseded by Decision 0015

## Historical context

This decision introduced optional absolute tile position on Character and
range-checked ResourceChunk::gather_at. It was an initial boundary for proving
transactional gathering, but it made tile movement and scattered resource
coordinates the primary interaction model.

## Superseding decision

Decision 0015 establishes biome-aware WorldSite destinations and discrete,
location-based player interactions. The low-level atomic Character::gather
operation remains useful. Tile-position and InteractionRange APIs are
transitional and must not be expanded as the primary player-facing interface.
