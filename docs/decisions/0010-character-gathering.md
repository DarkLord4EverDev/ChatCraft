# 0010: Add character-owned inventory and atomic gathering

- Status: accepted
- Date: 2026-12-11

## Context

The inventory foundation provides bounded item storage, but gameplay needs a
character aggregate and a first action that changes both character state and
world resource state. This must remain testable without a server or database.

## Decision

Add CharacterId and Character in engine::game. A character owns an Inventory;
account identity and transport identity remain application concerns.

Add finite ResourceNode values and Character::gather. Gathering validates
positive requested units, available resource, checked yield arithmetic, item
catalog membership, and inventory capacity before consuming node units. A
failed action leaves both the character inventory and resource node unchanged.

The domain method does not perform location, permission, tool, cooldown,
regeneration, or persistence checks. Those belong to application/world
orchestration and later systems.

## Consequences

- A first complete player action can be tested as a pure in-memory state
  transition.
- Inventory and resource depletion remain atomic within this operation.
- Resource nodes are not yet integrated into generated chunks or persisted.
- Character lifecycle, player accounts, gathering tools, crafting, and
  multiplayer synchronization remain future work.
