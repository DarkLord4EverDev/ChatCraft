# System overview

ChatCraft is a persistent, chat-first sandbox RPG with traditional RPG progression. Its systems separate reproducible world facts, mutable game state, player actions, and ways to present or store results. This describes responsibilities without prescribing a language, framework, database or deployment topology.

## Major systems

| System | Responsibility |
|---|---|
| World model | Shared spatial identity and relationships |
| World generation | Stable terrain, climate, biome and generated-content rules |
| Destination model | Meaningful sites, structures and activities |
| Gameplay state | Characters, inventories, depletion, ownership and progression |
| Action processing | Validation and authoritative state transitions |
| Persistence | State that cannot safely be regenerated |
| Presentation | Maps, summaries, chat responses and client views |

A system may run in one process or several services. Deployment choices must not change game rules.

## Three kinds of information

1. **Reproducible world facts** can be reconstructed from world identity, coordinates, rule versions and configuration.
2. **Mutable state** changes through play and cannot be recovered from generation alone: inventories, depletion, construction, ownership and progression.
3. **Derived views** combine information for a purpose, such as a map, chunk summary or chat response. A view is not authoritative state.

    world identity + rule versions + coordinates
                         |
                reproducible world facts
                         |
                  + mutable saved state
                         |
                 authoritative game state
                         |
                 derived views and responses

## Action lifecycle

A player action is a request, not a trusted state update.

1. Identify the actor and requested action.
2. Resolve the current location and target.
3. Validate permissions, prerequisites, quantities and current state.
4. Calculate the complete proposed result.
5. Apply the transition atomically.
6. Persist durable success before acknowledging it.
7. Return a structured outcome any client can present.

A failed action must not leave partial mutations. Retried critical requests must not apply twice; use idempotency identities or equivalent deduplication.

## Determinism and identity

Generated output is a function of explicit inputs: world seed, subsystem rule version, coordinates and configuration. Independent systems use independent deterministic derivations. A change to structure placement must not unexpectedly alter terrain or resource placement. Any rule change that alters generated output needs an explicit compatibility/version policy.

## Spatial organization

The world uses an integer tile grid grouped into chunks and larger regions. These units bound generation, caching and persistence work. They are not required to be the player's normal interaction unit: players primarily interact with meaningful locations and activities.

## Persistence and recovery

Do not save every reproducible tile by default. Save facts that cannot be reconstructed safely: player and character state, inventory, progression, player edits, construction, resource depletion, ownership, discoveries, quests, events and version metadata.

Persistence must define atomic updates, idempotent retries, corruption detection, safe writes, recovery and migrations. Saved changes need clear precedence over regenerated base data.

## Authority and concurrency

The authoritative host validates actions and owns canonical mutable state. Clients may cache and display information but cannot declare a successful state change. Independent spatial areas should be processed without one global world lock. Conflicting actions on the same inventory or deposit must be serialized or use transactional/version-check semantics. Simulation should be event-driven or scheduled around meaningful activity rather than a fixed global tick.

## Replaceable technology

A different language can implement the same rules; a different database can store the same logical records; a different chat provider can submit the same actions; a different renderer can consume the same summaries. A monolith or distributed deployment can preserve the same authority and consistency rules.
