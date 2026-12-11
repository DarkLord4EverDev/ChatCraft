# 0009: Add gameplay rules as a nested engine domain module

- Status: accepted
- Date: 2026-12-11

## Context

The world-generation foundation is ready for player-facing systems. Creating a
separate crate for every gameplay subsystem would contradict the modular
monolith decision and introduce boundaries before they are needed.

## Decision

Add engine::game as a nested domain module in the existing engine crate. The
first slice defines item identifiers, stack-limit definitions, an explicit
item catalog, and fixed-slot inventory operations. Insert, remove, and
inventory-to-inventory transfer are all-or-nothing.

## Consequences

- Gameplay rules remain independent of chat, HTTP, storage, and hosting.
- Inventory operations can be tested without a server or database.
- The application layer remains responsible for synchronizing concurrent
  player actions and for durable transaction semantics.
- Character lifecycle, gathering, crafting, and persistence remain separate
  follow-up work rather than speculative placeholders.
