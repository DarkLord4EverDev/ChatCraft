# Decision 0014: position-aware resource interactions

## Status

Accepted

## Context

Resource chunks now expose gathering by absolute tile coordinate, but callers
could invoke it without proving that the character was physically nearby. The
engine needs a small, deterministic interaction boundary before adding tools,
ownership, permissions, or cooldowns.

## Decision

- Give Character an optional absolute world-tile position. New characters are
  unplaced until the application sets a position.
- Represent interaction distance with an explicit InteractionRange measured
  in tiles.
- Use an inclusive Euclidean radius for range checks, with widened integer
  arithmetic so extreme world coordinates cannot overflow.
- Require ResourceChunk::gather_at to validate placement and range before
  invoking Character::gather.
- Keep the low-level Character::gather operation available as an atomic
  inventory/resource transition; orchestration paths should use the
  position-aware ResourceChunk API.

## Consequences

A character without a world position cannot gather through ResourceChunk.
The caller chooses the allowed range for each interaction. Tool checks,
permissions, ownership, cooldowns, movement validation, and persistence remain
separate responsibilities.
