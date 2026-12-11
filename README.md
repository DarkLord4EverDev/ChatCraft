# ChatCraft

ChatCraft is a persistent, multiplayer sandbox RPG designed around chat-first interaction. Players explore a shared procedural world, gather resources, craft items, build and claim places, and take part in traditional RPG activities such as quests and turn-based combat.

The project is being built from the engine outward. Its first milestones establish a deterministic, platform-independent world foundation; chat platforms, APIs, storage backends, and hosting are adapters around that core rather than dependencies of it.

## Project principles

- **Procedural, not AI-generated:** terrain and maps are produced by deterministic algorithms. The project does not depend on AI image generation or generated art assets.
- **Reproducible worlds:** a world seed, coordinates, and generator version define generated content.
- **Server-authoritative gameplay:** clients submit actions; the server validates and applies them.
- **Persistence by exception:** generated terrain is reproducible. Storage focuses on player changes and state that cannot be regenerated safely.
- **Bounded resource use:** generation, caching, and simulation must have explicit limits and be measured.
- **Portable core:** game rules and world logic do not depend on a particular chat platform, database, or web framework.
- **Small, reviewable changes:** prefer working vertical slices and clear interfaces over speculative frameworks.

## Development status

The engine has deterministic world generation, climate, biome and depression-conditioned drainage; compact chunks and regions; a bounded chunk cache; ASCII/PNG biome-map rendering; biome-aware site rules and deterministic placement over environment candidates; and gameplay foundations for item definitions, transactional inventories, discrete character locations, site-owned atomic resource gathering, and consolidated chunk gameplay overviews. Region-scale hydrology continuity, durable persistence, crafting, and multiplayer state remain future milestones.

## Repository layout

The Rust workspace starts with one platform-independent engine crate. Its code is organized into domain modules; separate crates will be introduced only when a boundary has a concrete reason to exist.

- engine/ — game-domain types, world systems, and deterministic procedural generation.
  - engine/src/game/ — character identity, inventory, resource gathering, and player-facing rules.
  - engine/src/world/ — world identity, coordinates, chunk data, site placement, regions, and map rendering.
  - engine/src/world/generator/ — noise, terrain, climate, biomes, and hydrology.
- .github/ — automation, contribution templates, and repository guidance.
- docs/ — architecture decisions, development workflow, and design notes.

The layout will evolve as responsibilities become concrete.

## Getting started

Install a current stable Rust toolchain with rustfmt and clippy, then run:

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace --all-targets

Run the local procedural-generation and cache workload probes with:

    cargo run --release -p engine --example noise_sampling
    cargo run --release -p engine --example cache_workload

Benchmark results depend on the machine and toolchain. Record both when comparing implementations; do not treat one machine's results as universal.

Map rendering is available through world::BiomeMap. See docs/architecture/world-rendering.md for its contract. See docs/architecture/gameplay.md for gameplay boundaries, docs/architecture/world-sites.md for biome-aware destinations, CONTRIBUTING.md for workflow, AGENTS.md for coding-agent guidance, and docs/architecture/README.md for architecture.

## Project guidance

- Human contributors: start with CONTRIBUTING.md.
- AI coding assistants: read AGENTS.md first, then relevant architecture notes. Treat repository code and tests as the source of truth.
- Record durable design decisions in docs/decisions/.

## License

No license has been selected yet. Until one is added, the repository should be treated as having no grant of permission beyond the rights provided by applicable law.
