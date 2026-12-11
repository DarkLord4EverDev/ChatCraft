# Decision 0015: biome-aware world sites and location-based gameplay

## Status

Accepted

## Context

The first gathering interaction API uses character tile positions and
interaction radii. That encourages scattered object interactions and frequent
movement, which is not the intended chat-first experience. Gameplay should
instead present meaningful destinations and a consolidated overview of what
can be done there. Destinations include constructed structures, natural
resource locations, and special points of interest.

## Decision

- Introduce a shared WorldSite model. Built structures, natural locations, and
  special points of interest are categories of one site identity system.
- Give each site a structured WorldSiteId containing world seed, site kind,
  and absolute anchor coordinate. Do not use display names or hash-only IDs.
- Keep terrain generation independent. Site placement consumes candidate
  anchors annotated with biome and water context supplied by world systems.
- Require environment-aware rules: ocean monuments need deep ocean, river
  fishing grounds need river hydrology, and oases need desert/lake context.
- Make placement deterministic and independent of candidate input order.
  Select at most one site per candidate using explicit rule priority.
- Expose available activities as typed data for consolidated location views.
- Treat player travel as discrete location selection. Coordinates remain
  internal generation/spatial data, not the normal interaction interface.
- Keep mutable reserves, depletion, NPCs, quests, ownership, discoveries,
  encounters, and events in persistent gameplay state layered over generated
  descriptors.

## Consequences

This initial catalog is not a complete world-population pipeline. Candidate
extraction from terrain/hydrology, runtime site state, site-owned resources,
and migration from tile-position gathering are follow-up changes.

Decision 0014 is superseded for new player-facing design. Its low-level atomic
Character::gather transaction remains reusable, but tile-range validation must
not be expanded as the primary gameplay interaction model.
