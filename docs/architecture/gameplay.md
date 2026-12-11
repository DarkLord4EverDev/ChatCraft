# Gameplay domain

## Boundary

Player-facing game rules live in engine::game. This module is part of the
platform-independent engine and must not depend on chat commands, HTTP,
database clients, rendering, or hosting.

Adapters translate external requests into typed domain operations. The engine
validates the operation and owns the resulting state transition. Persistence
will later store non-regenerable player state, but the in-memory model must not
assume a database or wire format.

## Characters and locations

CharacterId is an application-assigned stable identifier. Character owns its
inventory. The intended player location model is discrete: a character starts
at a chunk-level location and can travel to a specific WorldSite. Players do
not navigate the tile grid one tile at a time.

Tile and chunk coordinates remain essential for procedural generation,
rendering, site placement, maps, and internal spatial calculations. They are
not the normal player-facing interaction target. The existing tile-position
and InteractionRange APIs are transitional pending migration; do not extend
them for new gameplay features.

The generated WorldOverview provides one consolidated view of the sites and
deduplicated activities available in a chunk. Each site retains its own
activity list and will later expose site-specific state.

## Item definitions and inventory

ItemId is a stable engine-level identifier. ItemDefinition currently contains
the maximum stack size; display names, descriptions, recipes, rarity, and
other content metadata are intentionally deferred until the content model is
designed.

ItemCatalog is an explicit registry. Duplicate IDs are rejected rather than
silently replacing existing definitions. An inventory mutation that references
an item absent from the supplied catalog fails. Mutations also reject a supplied
stack limit that is smaller than an existing stack, preventing inconsistent
catalog versions from invalidating inventory state.

Inventory has a fixed slot capacity. Each slot contains one non-empty stack of
one item kind, and each stack is bounded by its registered ItemDefinition.
Multiple stacks of the same item are allowed when a quantity exceeds one
stack's limit or when prior slot order makes merging partial.

Insert, remove, and transfer are all-or-nothing operations:

- Insert fills existing matching stacks in slot order, then appends new stacks.
- Remove consumes matching stacks in slot order and removes empty slots.
- Transfer validates source quantity and destination capacity before changing
  either inventory. If validation fails, both inventories remain unchanged.

## Gathering

A ResourceNode is a finite deposit with a stable node ID, an item yield, a
remaining unit count, and a fixed yield per gathered unit. A zero remaining
count represents a depleted node; a zero yield is invalid.

Character::gather validates the requested amount, checks the deposit and yield
arithmetic, and inserts the reward into the character inventory before
consuming resource units. If the inventory is full, the item is unknown, the
requested amount is invalid, or the yield overflows, neither the inventory nor
the resource node changes.

ResourceChunk connects deterministic world placement to gameplay. It creates
runtime ResourceNode values from generated ResourceSpawn descriptors, resolves
ResourceKindId through an explicit ResourceItemMap, and currently supports
tile-coordinate lookup. World generation remains independent of gameplay item
definitions.

A loaded ResourceChunk owns depletion state for its lifetime. Keep it in the
application's chunk-state cache while active; reconstructing it from
procedural generation resets depletion. A future persistence layer must
restore saved node state before exposing a reloaded chunk.

The tile-based ResourceChunk::gather_at path is transitional. New gameplay
interactions should target a site/location and a stable deposit identifier,
not a tile coordinate or interaction radius. Resource deposits will move under
site-owned runtime state in a subsequent focused change. Tools, ownership,
permissions, and cooldowns remain caller responsibilities.

## Current limitations

- Inventory capacity is slot-based; weight, equipment slots, containers, and
  permissions are not modeled.
- Item definitions are runtime data and are not yet versioned or persisted.
- Character names, attributes, health, progression, equipment, and lifecycle
  transitions are not modeled.
- Gathering has no tool requirements, skills, permissions, cooldowns,
  regeneration, or durable world-state persistence.
- Inventory and gathering methods are in-memory domain operations, not durable
  transactions. A later persistence layer must preserve atomicity and
  idempotency across retries.

## Next gameplay work

Migrate character location and gathering to discrete WorldSite/location
identities, then attach resource deposits and activity summaries to site state.
Follow with crafting, tools, and activity-specific gameplay rules.
