# Gameplay domain

## Boundary

Player-facing game rules live in engine::game. This module is part of the
platform-independent engine and must not depend on chat commands, HTTP,
database clients, rendering, or hosting.

Adapters translate external requests into typed domain operations. The engine
validates the operation and owns the resulting state transition. Persistence
will later store non-regenerable player state, but the in-memory model must not
assume a database or wire format.

## Characters

CharacterId is an application-assigned stable identifier. Character owns its
inventory and an optional world-tile position. A character starts unplaced;
the application sets or clears its position as it enters or leaves the world.
It does not contain account credentials, chat-platform identity,
sessions, or persistence metadata. The application layer is responsible for
mapping an authenticated player/account to a character and serializing
concurrent mutations.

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
ResourceKindId through an explicit ResourceItemMap, and supports lookup and
gathering by absolute tile coordinate and resource kind. World generation
remains independent of gameplay item definitions.

A loaded ResourceChunk owns depletion state for its lifetime. Keep it in the
application's chunk-state cache while it is active; reconstructing it from
procedural generation resets depletion. A future persistence layer must
restore saved node state before exposing a reloaded chunk.
ResourceChunk::gather_at requires an explicit InteractionRange and checks the
character's current position before invoking the atomic gather operation.
Range is an inclusive Euclidean radius in tiles, evaluated with widened
integer arithmetic. An unplaced character cannot gather through this API.
Tools, ownership, permissions, and cooldowns remain caller responsibilities.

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

Add tool requirements and action permissions/cooldowns on top of the position-
aware gathering boundary, then build crafting on the existing all-or-nothing
inventory primitives.
