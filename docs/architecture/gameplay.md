# Gameplay state and action rules

**Status: Early foundations.** Character locations, bounded inventories and atomic in-memory gathering operations exist. Crafting, combat, quests, progression and durable multiplayer state are not implemented.

## Domain boundary

Game rules are independent of chat syntax, network protocols, databases, rendering and hosting. External requests are translated into game actions; game rules decide whether actions are valid and what transition they produce.

A client must never be trusted to submit the final inventory, resource reserve or ownership value. It submits intent. The authoritative host validates and applies the transition.

## Characters and locations

A character has a stable identity, inventory and discrete location. The current model can identify a chunk or a specific world site. The intended interaction model is travel between meaningful destinations rather than tile-by-tile movement.

## Inventory model

An inventory has a fixed slot capacity. Each occupied slot contains one item kind and a positive quantity bounded by that item's registered stack limit. Multiple stacks of the same item are allowed.

Insertion fills matching partial stacks in slot order, then uses empty capacity. Removal consumes matching stacks in slot order and removes empty stacks. Transfer validates both sides before changing either inventory. Unknown items or inconsistent stack limits are rejected. Failed operations leave inventory unchanged.

The current item definition contains an identifier and maximum stack size. Names, descriptions, equipment, weight, rarity and recipes are not yet part of the model.

## Gathering model

A deposit is a finite reserve with stable identity, item yield, remaining units and fixed yield per gathered unit. A gathering action checks location, requested amount, remaining reserve, item mapping, arithmetic and inventory capacity. The inventory reward is validated before reserve units are consumed. If any check fails, neither inventory nor deposit changes.

Site-owned deposits use owning site identity plus deposit identity. A character must be at the owning site to gather from them.

## Atomicity and retries

An action changing multiple pieces of state must behave as one transition. Gathering cannot update inventory but fail to reduce the deposit, or reduce the deposit but fail to award the item.

In one process, validate a proposed result before committing all mutations under appropriate synchronization. In a persistent multiplayer system, use a database transaction or equivalent conditional update with version checks.

Critical requests need an idempotency key or durable action identity. Repeating a successful request after a timeout must return the original outcome rather than apply it again.

## Future gameplay systems

Crafting, equipment, attributes, classes, progression, turn-based combat, NPCs, quests, player construction, ownership, territories, guilds, trading and durable character/world persistence are planned, not current playable features. Each system should define state transitions, validation, failure behavior and persistence needs before being exposed through chat commands.
