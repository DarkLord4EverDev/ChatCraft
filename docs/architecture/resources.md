# Resource placement, deposits and gathering

**Status: Partial implementation.** Resource placement descriptors and mutable deposits exist. A canonical player-facing resource catalog, fully conditioned distribution and durable depletion storage are incomplete.

## Separate concepts

Three identities must remain distinct: resource kind describes what exists; inventory item kind describes what a character receives; deposit identity identifies one mutable reserve at a location. An explicit mapping connects resource kind to inventory item.

## Reproducible placement

A placement decision is derived from world seed, absolute position, resource kind, placement configuration and resource-rule version. Each position/kind decision is independent, so generation order and unrelated random decisions cannot change it.

Current rules include placement density, inclusive reserve bounds and fixed yield per gathered unit. Placement is not fully conditioned on elevation, biome, caves or structures. These are provisional mechanics, not a balanced geology model.

## Generated facts versus mutable reserves

Generation describes where a deposit exists and its initial reserve. Gathering changes the remaining reserve. Regenerating the original descriptor must not restore a depleted deposit in a persistent world.

Site-owned deposits use stable site identity together with deposit identity. This prevents deposits at different sites from colliding merely because local identifiers match.

## Gathering as an atomic action

A gathering request identifies actor, current location, deposit and requested quantity. Validate before committing:
1. The actor is at the deposit's owning site or valid interaction location.
2. The requested quantity is positive and available.
3. The resource-to-item mapping exists.
4. The resulting item quantity is valid.
5. Inventory capacity and stack constraints permit the reward.

Reward insertion and reserve reduction form one logical transaction. If either side fails, neither side changes. A retry must not grant the same reward twice.

The current in-memory operation validates inventory insertion before consuming the deposit. Durable multiplayer behavior still requires a transactional persistence boundary or equivalent versioned conditional update.

## Persistence and regeneration

Save depletion before mutable site state is evicted. Restore saved depletion before making a reloaded site available for gathering.

If generation rules change, decide whether existing deposit identities and reserves remain attached to old locations, are migrated or are reset. Silent regeneration can duplicate or erase player-earned value.

Open work includes canonical resource names, biome/elevation/cave-aware distributions, tools and skills, permissions, cooldowns, regeneration, transactional durable gathering and version migration.
