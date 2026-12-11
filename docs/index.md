<div class="hero" markdown>
  <div>
    <div class="hero__eyebrow">ChatCraft · Technical reference</div>
    # Inside the world

    A practical guide to the rules behind ChatCraft — written so the ideas can be reproduced in any language or stack.

    <div class="hero__actions">
      [Explore the architecture](architecture/README.md)
      [View project status](status.md){ .secondary }
    </div>
  </div>
  <img class="hero__art" src="assets/images/technical-systems.svg" width="520" height="300" alt="Illustrative diagram of world facts, game rules, saved state and player views">
</div>

<div class="feature-strip">
  <div><strong>Language-neutral</strong><span>Understand the rules</span></div>
  <div><strong>Reproducible</strong><span>Follow inputs and outputs</span></div>
  <div><strong>Honest status</strong><span>See what exists today</span></div>
</div>

## Explore the systems

<div class="grid cards technical-home-cards" markdown>

-   :material-compass-outline: **System overview**

    World generation, mutable state, gameplay and presentation.

    [Explore the system](architecture/README.md)

-   :material-earth: **World generation**

    Terrain, climate, biomes, drainage and deterministic placement.

    [Understand the world](architecture/world-generation.md)

-   :material-map-marker-radius: **World content**

    Sites, structures, resources and meaningful destinations.

    [Explore world content](architecture/world-sites.md)

-   :material-database: **State and storage**

    Chunks, regions, caching, persistence and safe state changes.

    [Explore data and state](architecture/chunks-and-regions.md)

-   :material-map: **Rendering and Playground**

    How world facts become map layers and interactive views.

    [Explore presentation](architecture/world-rendering.md)

-   :material-clipboard-check-outline: **Project status**

    Implemented foundations, incomplete systems and planned work.

    [Read current status](status.md)

</div>

## Documentation

<div class="technical-home-sections" markdown>

- **Architecture** — system behavior, algorithms and reproducible rules.
- **Project** — current status, roadmap and shared terminology.
- **Decisions** — the reasoning behind durable design choices.
- **Developer reference** — contribution and repository-specific guidance.

</div>

<div class="subtle-note">Looking for player guidance? Visit the <a href="game/">Game Wiki</a>. This section explains how the systems work, not how to play.</div>
