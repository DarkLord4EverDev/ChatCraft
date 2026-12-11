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

The foundation is in place, and the first procedural-generation slice is under development. It introduces deterministic random streams, a noise abstraction, a portable initial noise backend, and a two-layer terrain prototype. Biomes, rivers, resources, persistence, rendering, and gameplay are intentionally separate follow-up milestones.

## Repository layout

The Rust workspace starts intentionally small. Code is split into crates when a boundary has a real reason to exist, not merely to create a directory for every planned feature.

- crates/chatcraft-core/ — platform-independent domain types and foundational world concepts.
- crates/chatcraft-worldgen/ — deterministic noise sampling and procedural terrain generation.
- .github/ — automation, contribution templates, and repository guidance.
- docs/ — architecture decisions, development workflow, and design notes.

The layout will evolve as responsibilities become concrete.

## Getting started

Install a current stable Rust toolchain with rustfmt and clippy, then run:

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace --all-targets

Run the local procedural-generation benchmarks with:

    cargo run --release -p chatcraft-worldgen --example noise_sampling

Benchmark results depend on the machine and toolchain. Record both when comparing implementations; do not treat one machine's results as universal.

See CONTRIBUTING.md for the development workflow, AGENTS.md for coding-agent guidance, and docs/architecture/README.md for the architectural direction.

## Project guidance

- Human contributors: start with CONTRIBUTING.md.
- AI coding assistants: read AGENTS.md first, then the relevant architecture notes. Treat repository code and tests as the source of truth; do not invent project decisions.
- Design decisions: record durable, consequential choices in docs/decisions/.

## License

No license has been selected yet. Until one is added, the repository should be treated as having no grant of permission beyond the rights provided by applicable law.
