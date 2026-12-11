# System overview

<div class="page-intro">ChatCraft separates reproducible world facts, mutable game state, player actions and derived views. These boundaries keep game rules portable across languages, databases and deployment styles.</div>

| System | Responsibility | Main contract |
|---|---|---|
| World model | Shared spatial identity and relationships | Coordinates and ownership |
| World generation | Terrain, climate, biomes and generated content | Seed + rules + position → stable facts |
| Destination model | Sites, structures and activities | Environment-qualified descriptors |
| Gameplay state | Characters, inventory, depletion and progression | Validated state transitions |
| Action processing | Permissions, prerequisites and outcomes | Intent → atomic result |
| Persistence | Facts that cannot safely be regenerated | Durable, versioned state |
| Presentation | Maps, summaries and chat responses | Derived views, never authority |

## The three information layers

<div class="grid cards" markdown>

-   :material-earth: **Generated world facts**

    ---

    Reconstructed from world identity, coordinates, configuration and rule versions.

-   :material-account-edit: **Mutable game state**

    ---

    Changes through play: inventories, depletion, construction, ownership and progression.

-   :material-eye-outline: **Derived views**

    ---

    Maps, chunk summaries and chat responses assembled for a particular client or purpose.

</div>

A generated descriptor is not the same thing as a saved player change. A map or summary is not the authority for either.

## How an action becomes game state

1. **Receive intent** — identify the actor and requested action.
2. **Resolve context** — find the current location, target and relevant state.
3. **Validate** — check permissions, prerequisites, quantities and limits.
4. **Calculate** — prepare the complete proposed result without partial mutation.
5. **Commit** — apply the transition atomically.
6. **Persist** — save durable success before acknowledging it.
7. **Respond** — return a structured outcome any client can present.

!!! success "Core invariant"
    A failed action must leave no partial changes. Retrying a successful critical request must not apply it a second time.

## Determinism and compatibility

Generated output is a function of explicit inputs: world seed, subsystem rule version, coordinates and configuration. Independent systems use independent deterministic derivations, so changing structure placement must not unexpectedly change terrain or resource placement.

Exact cross-language compatibility requires canonical input encoding, ordering, numeric precision, rounding and explicit hash/random algorithms. Unspecified language defaults are not a compatibility contract.

## Spatial organization

The world uses an integer tile grid grouped into chunks and larger regions. These units bound generation, caching and persistence work. Players primarily interact with meaningful destinations and activities rather than needing to understand the tile grid.

## Persistence boundary

Save facts that cannot be reconstructed safely: character state, inventory, progression, player edits, construction, resource depletion, ownership, discoveries, quests, events and version metadata. Do not save every generated tile by default.

Persistence needs atomic updates, idempotent retries, corruption detection, safe writes, recovery and migrations. Saved changes take precedence over regenerated base data.

## Authority and concurrency

The authoritative host validates actions and owns canonical mutable state. Clients may cache and display information but cannot declare a successful state change. Independent spatial areas should proceed without one global world lock; conflicting actions on the same inventory or deposit must be serialized or use transactional/version-check semantics.

Simulation should be event-driven or scheduled around meaningful activity rather than a fixed global tick.

## Replaceable technology

A different language can implement the same rules; a different database can store the same logical records; a different chat provider can submit the same actions; and a different renderer can consume the same summaries. A monolith or distributed deployment can preserve the same authority and consistency rules.
