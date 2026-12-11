# Gameplay domain

## Boundary

Player-facing game rules live in engine::game. This module is part of the
platform-independent engine and must not depend on chat commands, HTTP,
database clients, rendering, or hosting.

Adapters translate external requests into typed domain operations. The engine
validates the operation and owns the resulting state transition. Persistence
will later store non-regenerable player state, but the in-memory model must not
assume a database or wire format.

## Item definitions

ItemId is a stable engine-level identifier. ItemDefinition currently contains
the maximum stack size; display names, descriptions, recipes, rarity, and
other content metadata are intentionally deferred until the content model is
designed.

ItemCatalog is an explicit registry. Duplicate IDs are rejected rather than
silently replacing existing definitions. An inventory mutation that references
an item absent from the supplied catalog fails. Mutations also reject a supplied
stack limit that is smaller than an existing stack, preventing inconsistent
catalog versions from invalidating inventory state.

## Inventory

Inventory has a fixed slot capacity. Each slot contains one non-empty stack of
one item kind, and each stack is bounded by its registered ItemDefinition.
Multiple stacks of the same item are allowed when a quantity exceeds one
stack's limit or when prior slot order makes merging partial.

Insert, remove, and transfer are all-or-nothing operations:

- Insert fills existing matching stacks in slot order, then appends new stacks.
- Remove consumes matching stacks in slot order and removes empty slots.
- Transfer validates source quantity and destination capacity before changing
  either inventory. If validation fails, both inventories remain unchanged.

The engine does not choose how an inventory is synchronized between threads.
The application/server layer owns the transaction boundary around a player
operation and must prevent concurrent writes to the same inventory.

## Current limitations

- Inventory capacity is slot-based; weight, equipment slots, containers, and
  permissions are not modeled.
- Item definitions are runtime data and are not yet versioned or persisted.
- There is no player identity, character lifecycle, gathering, crafting, trade,
  or multiplayer transaction service in this slice.
- Inventory methods are in-memory domain operations, not durable transactions.
  A later persistence layer must preserve atomicity and idempotency across
  retries.

## Next gameplay work

Add character identity and lifecycle around inventory, then introduce
server-authoritative gathering actions that consume world resources and award
items through these inventory operations. Crafting should reuse the same
all-or-nothing inventory primitives.
