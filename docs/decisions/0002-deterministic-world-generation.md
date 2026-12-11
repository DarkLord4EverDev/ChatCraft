# 0002: Make world generation deterministic

- Status: Accepted
- Date: 2026-12-11

## Context

The world is too large to generate and persist in full. Terrain must be
reconstructible on demand, while player changes and unique gameplay state need
to survive restarts and generator evolution.

## Decision

Generated world content is defined by explicit inputs: world seed, generator
version, coordinates, and relevant parameters. Independent systems should use
stable derived random streams so unrelated generation features do not perturb
one another.

Persist player modifications and non-regenerable state rather than every
unchanged generated tile.

## Consequences

- Determinism is a testable contract, not an implementation detail.
- Generator versions must be tracked before worlds become persistent.
- Changes to generation algorithms require an explicit compatibility and
  migration policy.
- Rendering must consume generated world data; it is not a source of world
  truth.
