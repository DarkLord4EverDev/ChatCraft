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
inventory and a discrete CharacterLocation. A new character starts at
Chunk(0, 0). Travel selects another chunk or a WorldSite; players do not
navigate the tile grid one tile at a time.

Chunk and tile coordinates remain essential for procedural generation,
rendering, site placement, maps, and internal spatial calculations. They are
not the normal player-facing interaction target. Character's tile position and
InteractionRange APIs remain transitional spatial primitives and must not be
used to design new player-facing gameplay.

WorldOverview provides the generated sites and deduplicated activities in a
chunk. ChunkGameplayOverview joins that generated view with loaded
SiteResources, returning every site, its activities, and current resource
deposit summaries in one response. Missing resource state remains distinct from a known empty deposit list;
orphaned or duplicate state is rejected.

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

SiteResourceCatalog defines which resource kinds belong to each site kind and
the deterministic deposit-count and reserve ranges. SiteResourceGenerator
uses the site's stable identity and explicit generator version to generate
reproducible deposits, resolving resource kinds through an explicit
ResourceItemMap. SiteResources then owns the mutable deposits belonging to
that WorldSite. Deposit IDs are unique
within their site, and the site/deposit pair is the complete resource identity.
Gathering requires CharacterLocation::Site to match the owning site before
invoking the atomic Character::gather transition. A failed inventory insert
leaves both inventory and deposit unchanged.

ResourceChunk still connects tile-based procedural resource placement to
runtime chunk state for transitional/internal use. It must not become the
player-facing gathering interface. New resource gameplay should use
site-owned deposits and stable deposit IDs.

SiteResources is runtime state. Keep it in the active site's state cache and
persist depletion before evicting or regenerating the site. Tool requirements,
permissions, cooldowns, regeneration, and durable storage remain separate
rules and application responsibilities.

## Current limitations

- Inventory capacity is slot-based; weight, equipment slots, containers, and
  permissions are not modeled.
- Item definitions are runtime data and are not yet versioned or persisted.
- Character names, attributes, health, progression, equipment, and lifecycle
  transitions are not modeled.
- Site deposit counts and reserves are generated deterministically from
  provisional content rules. Fishing conditions, richer mining layers, and
  regeneration are future work.
- Inventory and gathering methods are in-memory domain operations, not durable
  transactions. A later persistence layer must preserve atomicity and
  idempotency across retries.

## Next gameplay work

Add site-specific NPCs, services, quests, crafting, fishing conditions, richer
mine layers, and activity rules. Durable persistence and region-scale
hydrology continuity remain separate infrastructure milestones.
