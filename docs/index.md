<div class="hero" markdown>
  <div>
    <div class="hero__eyebrow">ChatCraft · Technical reference</div>
    # Inside the world

    A clear, reproducible explanation of the systems that make ChatCraft work — independent of programming language, framework or hosting stack.

    <div class="hero__actions">
      [Explore the architecture](architecture/README.md)
      [View project status](status.md){ .secondary }
    </div>
  </div>
  <img class="hero__art" src="assets/images/technical-systems.svg" alt="Diagram showing world facts, game rules, saved state, validation and player views">
</div>

<div class="feature-strip">
  <div><strong>Language-neutral</strong><span>Rules, not implementation details</span></div>
  <div><strong>Reproducible</strong><span>Inputs, outputs and invariants</span></div>
  <div><strong>Honest status</strong><span>Implemented, partial and planned</span></div>
</div>

## Find your way

<div class="grid cards" markdown>

-   :material-compass-outline: **System overview**

    ---

    Understand how world generation, mutable state, gameplay and presentation fit together.

    [Explore the system](architecture/README.md)

-   :material-earth: **World generation**

    ---

    Terrain, climate, biomes, drainage and deterministic content placement.

    [Understand the world](architecture/world-generation.md)

-   :material-map-marker-radius: **World content**

    ---

    Sites, structures, resources and the rules that make destinations meaningful.

    [Explore world content](architecture/world-sites.md)

-   :material-database: **State and storage**

    ---

    Chunks, regions, caching, persistence boundaries and safe state changes.

    [Explore data and state](architecture/chunks-and-regions.md)

-   :material-map: **Rendering and Playground**

    ---

    How world facts become map layers, summaries and interactive views.

    [Explore presentation](architecture/world-rendering.md)

-   :material-clipboard-check-outline: **Project status**

    ---

    See what exists today, what is incomplete and what remains planned.

    [Read current status](status.md)

</div>

## Documentation map

| Section | What it answers |
|---|---|
| **Architecture** | How each game system behaves and how its rules can be reproduced |
| **Project** | Current implementation status, roadmap and shared terminology |
| **Decisions** | Why durable system choices were made and what alternatives were considered |
| **Developer reference** | How to work with this particular repository |

<div class="subtle-note">Looking for player guidance? Open the <a href="game/">Game Wiki</a>. This section is for understanding internal system behavior, not for learning how to play.</div>
