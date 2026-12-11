# Structure generation and composition

**Status: Partial implementation.** ChatCraft has a deterministic catalog of 26 structure kinds, eligibility rules, categories, footprints and generated descriptors. It does not yet have complete building blueprints or global cross-boundary collision resolution.

## Structure descriptor

A generated structure is a world-content record describing a kind of place at a stable world position. Its descriptor includes category, anchor, footprint and environmental context. It is not a building layout: rooms, walls, floors, roofs, doors, furniture, terrain edits and player construction require a separate composition model.

## Catalog and eligibility

Each catalog rule defines structure kind and category, eligible biome and water conditions, placement density or rarity, priority, footprint dimensions and anchor convention, and a rule version. The current catalog spans settlements, industry, maritime locations, wilderness, landmarks and dungeons. These are initial content rules, not final balance.

A candidate is eligible only when all required environmental facts are present. A river structure requires river context; a cave entrance requires cave topology; an oasis settlement requires actual lake/oasis context.

## Deterministic selection

For each candidate anchor:
1. Gather applicable catalog rules.
2. Reject rules whose environmental requirements are unmet.
3. Order remaining rules by explicit priority and stable kind identifier.
4. Evaluate rarity using a deterministic decision derived from world identity, rule version, kind and absolute anchor.
5. Apply the catalog's conflict policy.
6. Produce a descriptor with stable identity and declared footprint.

Selection must not depend on candidate enumeration order, process scheduling or neighboring chunk request order.

## Stable identity

A structure identity is derived from canonical world identity, kind and absolute anchor. Display names are not identity. A compatible implementation must specify canonical field encoding and must not rely on a language's default hash function.

If a generator revision moves or removes structures in a persistent world, player-owned changes and references need an explicit migration or alias policy.

## Footprints and cross-boundary conflicts

A footprint describes the rectangular area occupied relative to the anchor. The anchor's owning chunk is the canonical owner, even when the footprint extends into neighboring chunks.

Current overlap suppression is local to the generated chunk. It does not guarantee that structures anchored on opposite sides of a chunk boundary cannot overlap.

A correct global policy must evaluate a sufficient neighborhood, apply one stable ordering to competing candidates, and assign each accepted structure to exactly one canonical owner. Results must be identical regardless of which chunk is generated first. Tests must include footprints crossing edges and corners, reverse request order and duplicate candidate delivery.

## Blueprint composition: next design stage

Blueprints should be separate from generated descriptors and terrain tile identifiers. A reusable blueprint model should describe rooms and connected spaces; foundations and floors; walls, openings, doors and windows; roofs and vertical transitions; stairs and access paths; decorations and functional components.

A variant defines local bounds, entrances, component relationships and valid orientations. Rotation must transform every component and the declared bounds consistently. Validation rejects components outside the footprint, invalid connections, blocked entrances and impossible vertical relationships.

Begin with a few coherent archetypes and a reusable extension model. Do not fabricate detailed layouts for every catalog entry before composition rules exist.

## Current limitations

There are no tile-by-tile blueprints, terrain modifications, global cross-chunk collision guarantees, durable ownership/damage/construction state or complete environmental prerequisites for every catalog entry.
