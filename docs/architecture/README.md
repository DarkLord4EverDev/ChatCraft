# System overview

<div class="page-intro">ChatCraft separates reproducible world facts, mutable game state, player actions and derived views. These boundaries keep game rules portable across languages, databases and deployment styles.</div>

## The system at a glance

<div class="system-map" markdown>

<div class="system-map__row"><span class="system-map__label">World identity</span><strong>Seed · coordinates · rule versions</strong><span class="system-map__note">Inputs that make generated facts reproducible</span></div>
<div class="system-map__connector">↓</div>
<div class="system-map__row"><span class="system-map__label">Generated facts</span><strong>Terrain · climate · sites · structures · resources</strong><span class="system-map__note">Reconstructed when needed; not saved tile by tile</span></div>
<div class="system-map__connector">↓</div>
<div class="system-map__row system-map__row--accent"><span class="system-map__label">Game rules</span><strong>Intent → validation → atomic state transition</strong><span class="system-map__note">The authoritative host decides what actually happens</span></div>
<div class="system-map__connector">↓</div>
<div class="system-map__row"><span class="system-map__label">Persistent state</span><strong>Characters · inventory · edits · depletion · ownership</strong><span class="system-map__note">Only facts that cannot safely be regenerated</span></div>
<div class="system-map__connector">↓</div>
<div class="system-map__row"><span class="system-map__label">Derived views</span><strong>Maps · summaries · chat responses</strong><span class="system-map__note">Replaceable presentation; never the source of authority</span></div>

</div>

## The main boundaries

| System | Responsibility | Main contract |
|---|---|---|
| World model | Shared spatial identity and relationships | Coordinates and ownership |
| World generation | Terrain, climate, biomes and generated content | Seed + rules + position → stable facts |
| Destination model | Sites, structures and activities | Environment-qualified descriptors |
| Gameplay state | Characters, inventory, depletion and progression | Validated state transitions |
| Action processing | Permissions, prerequisites and outcomes | Intent → atomic result |
| Persistence | Facts that cannot safely be regenerated | Durable, versioned state |
| Presentation | Maps, summaries and chat responses | Derived views, never authority |

## Three kinds of information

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

<div class="process-flow action-flow" markdown>

<div class="process-step"><span class="step-index">01</span><strong>Receive intent</strong><p>Identify the actor and requested action.</p></div>
<div class="process-step"><span class="step-index">02</span><strong>Resolve context</strong><p>Find the location, target and relevant state.</p></div>
<div class="process-step"><span class="step-index">03</span><strong>Validate</strong><p>Check permissions, prerequisites, quantities and limits.</p></div>
<div class="process-step"><span class="step-index">04</span><strong>Calculate</strong><p>Prepare the complete proposed result without mutation.</p></div>
<div class="process-step"><span class="step-index">05</span><strong>Commit</strong><p>Apply the transition atomically.</p></div>
<div class="process-step"><span class="step-index">06</span><strong>Persist</strong><p>Save durable success before acknowledging it.</p></div>
<div class="process-step"><span class="step-index">07</span><strong>Respond</strong><p>Return a structured outcome any client can present.</p></div>

</div>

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
