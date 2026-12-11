# Gameplay domain

## Boundary

Player-facing game rules live in engine::game. This module is part of the
platform-independent engine and must not depend on chat commands, HTTP,
database clients, rendering, or hosting.

Adapters translate external requests into typed domain operations. The engine
validates operations and owns state transitions. Persistence will store
non-regenerable player state, but the in-memory model must not assume a
database or wire format.

## Characters and locations

CharacterId is an application-assigned stable identifier. Character owns its
inventory. The intended player location model is discrete: a character begins
at a chunk-level starting location and can travel to a specific WorldSite.
Players do not navigate the tile grid one tile at a time.

Tile and chunk coordinates remain essential for procedural generation,
rendering, site placement, maps, and internal spatial calculations. They are
not the normal player-facing interaction target. The existing tile-position
and InteractionRange APIs are transitional pending migration; do not extend
them for new gameplay features.

## Item definitions and inventory

ItemId is a stable engine-level identifier. ItemDefinition currently contains
the maximum stack size; display names, descriptions, recipes, rarity, and
other content metadata are deferred until the content model is designed.

ItemCatalog is an explicit registry. Duplicate IDs are rejected. An inventory
mutation referencing an item absent from the supplied catalog fails. Mutations
also reject a supplied stack limit smaller than an existing stack.

Inventory has a fixed slot capacity. Each slot contains one non-empty stack
bounded by its registered ItemDefinition. Multiple stacks of one item are
allowed when quantity exceeds one stack's limit or prior slot order makes
merging partial.

Insert, remove, and transfer are all-or-nothing:
- Insert fills matching stacks in slot order, then appends new stacks.
- Remove consumes matching stacks in slot order and removes empty slots.
- Transfer validates source quantity and destination capacity before changing
  either inventory. If validation fails, both inventories remain unchanged.

## Gathering

A ResourceNode is a finite deposit with a stable node ID, an item yield, a
remaining unit count, and a fixed yield per gathered unit. A zero remaining
count represents a depleted node; a zero yield is invalid.

Character::gather validates the requested amount, checks deposit and yield
arithmetic, and inserts the reward into inventory before consuming resource
units. Failure leaves inventory and resource unchanged.

ResourceChunk currently connects deterministic world placement to gameplay.
It creates runtime ResourceNode values from generated ResourceSpawn
descriptors and resolves ResourceKindId through an explicit ResourceItemMap.
Its loaded state owns depletion while active; persistence must restore saved
depletion before a regenerated chunk is exposed.

The tile-based ResourceChunk::gather_at path is transitional. New gameplay
interactions should target a site/location and stable deposit identifier,
not a tile coordinate or interaction radius. Resource deposits will move
under site-owned runtime state in a subsequent focused change. Tools,
ownership, permissions, and cooldowns remain separate domain rules.

## Current limitations

- Inventory capacity is slot-based; weight, equipment, containers, and
  permissions are not modeled.
- Item definitions are runtime data and are not yet versioned or persisted.
- Character attributes, health, progression, equipment, and lifecycle are
  not modeled.
- Gathering has no tool requirements, skills, permissions, cooldowns,
  regeneration, or durable world-state persistence.
- Inventory and gathering methods are in-memory domain operations, not durable
  transactions. Persistence must preserve atomicity and idempotency on retries.

## Next gameplay work

Migrate character location and gathering to discrete WorldSite/location
identities, then attach resource deposits and activity summaries to site state.
Follow with crafting, tools, and activity-specific gameplay rules.
