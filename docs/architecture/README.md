# How ChatCraft fits together

<div class="page-intro">ChatCraft has two connected paths: one creates a reproducible world, the other changes that world through authoritative game actions. Persistence preserves those changes; presentation lets different clients explore the result.</div>

## Two paths, one world

<div class="architecture-map" markdown>
  <div class="architecture-lane">
    <div class="architecture-lane__heading"><span>01</span><strong>Build the world</strong><small>Deterministic · reconstructable</small></div>
    <div class="architecture-node"><strong>World identity</strong><span>Seed · coordinates · rule versions</span></div><div class="architecture-arrow">↓</div>
    <div class="architecture-node"><strong>World generation</strong><span>Terrain · climate · biomes · drainage</span></div><div class="architecture-arrow">↓</div>
    <div class="architecture-node"><strong>World content</strong><span>Sites · structures · resource descriptors</span></div>
    <div class="architecture-lane__foot">Explicit inputs and rules reconstruct the same base facts.</div>
  </div>
  <div class="architecture-join"><span>World context</span><b>＋</b><span>Player intent</span></div>
  <div class="architecture-lane architecture-lane--action">
    <div class="architecture-lane__heading"><span>02</span><strong>Change the world</strong><small>Validated · authoritative</small></div>
    <div class="architecture-node"><strong>Player action</strong><span>Actor · intent · target</span></div><div class="architecture-arrow">↓</div>
    <div class="architecture-node architecture-node--accent"><strong>Game rules</strong><span>Resolve · validate · calculate · commit</span></div><div class="architecture-arrow">↓</div>
    <div class="architecture-node"><strong>Mutable state</strong><span>Inventory · edits · depletion · ownership</span></div>
    <div class="architecture-lane__foot">Only a valid, committed transition becomes a game-state change.</div>
  </div>
  <div class="architecture-bottom">
    <div><span class="eyebrow">Preserve</span><strong>Persistence</strong><p>Save facts that cannot safely be regenerated. Version and protect durable changes.</p></div>
    <div><span class="eyebrow">Present</span><strong>Derived views</strong><p>Build maps, summaries and chat responses from authoritative facts. Views never become authority.</p></div>
  </div>
</div>

The paths meet when an action needs world context. Gathering, for example, uses a generated deposit descriptor and current inventory; the rules validate both, then commit the reward and deposit reduction as one logical result.

## The boundaries that matter

| Boundary | What belongs here | What it must guarantee |
|---|---|---|
| World identity | Seed, coordinates and rule versions | Stable inputs for reproducible facts |
| Generation | Terrain, climate and generated descriptors | Output depends on explicit inputs |
| Game rules | Permissions, prerequisites and outcomes | Invalid actions do not partially mutate state |
| Mutable state | Characters, inventory, edits and ownership | Conflicting changes are coordinated |
| Persistence | Non-regenerable player and world changes | Durable, recoverable and versioned records |
| Presentation | Maps, summaries and chat interfaces | Replaceable views, never authority |

## Trace one action from request to result

<div class="process-flow action-flow" markdown>
<div class="process-step"><span class="step-index">01</span><strong>Receive intent</strong><p>Identify the actor and requested action.</p></div>
<div class="process-step"><span class="step-index">02</span><strong>Resolve context</strong><p>Find the location, target and current state.</p></div>
<div class="process-step"><span class="step-index">03</span><strong>Validate</strong><p>Check permissions, prerequisites, quantities and limits.</p></div>
<div class="process-step"><span class="step-index">04</span><strong>Calculate</strong><p>Prepare the complete result without mutation.</p></div>
<div class="process-step"><span class="step-index">05</span><strong>Commit</strong><p>Apply the transition atomically.</p></div>
<div class="process-step"><span class="step-index">06</span><strong>Persist</strong><p>Durably record the change before acknowledging success.</p></div>
<div class="process-step"><span class="step-index">07</span><strong>Respond</strong><p>Return a structured outcome for any client.</p></div>
</div>

!!! success "The invariant"
    A failed action leaves no partial changes. Retrying a successful critical request must not apply it a second time.

## Follow a subsystem

<div class="system-topic-grid" markdown>
<div><strong>World generation</strong><p>How explicit inputs produce terrain, climate and deterministic content.</p><a href="world-generation.md">Read generation →</a></div>
<div><strong>World locations</strong><p>How meaningful destinations are placed and described independently of visual layouts.</p><a href="world-locations.md">Read locations →</a></div>
<div><strong>Spatial data</strong><p>How chunks, regions and bounded caches organize a large world.</p><a href="chunks-and-regions.md">Read spatial organization →</a></div>
<div><strong>Gameplay</strong><p>How characters, inventory and actions obey consistent rules.</p><a href="gameplay.md">Read gameplay logic →</a></div>
<div><strong>Persistence</strong><p>What must be saved and how durable changes stay safe.</p><a href="resources.md">Read state and resources →</a></div>
<div><strong>Rendering</strong><p>How generated facts become maps and interactive views.</p><a href="world-rendering.md">Read rendering →</a></div>
<div><strong>Client boundary</strong><p>How the Playground inspects world data without owning it.</p><a href="wasm-contract.md">Read the client contract →</a></div>
</div>

## Design constraints

- **Reproducibility:** generated output depends on explicit inputs, canonical rules and versioned algorithms.
- **Authority:** clients request actions and display results; they do not decide whether a change succeeded.
- **Bounded work:** generate spatial data on demand, bound memory use and avoid a global simulation tick.
- **Portability:** rules describe behavior, not a required language, database or deployment topology.

A different implementation can preserve these contracts. The architecture is defined by its rules and invariants, not by a particular technology stack.
