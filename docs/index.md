# ChatCraft Technical Wiki

The technical reference for **ChatCraft**, a persistent multiplayer sandbox RPG built around chat-first interaction.

This wiki documents what exists, why it is designed that way, what remains incomplete, and how planned systems fit together. It is version-controlled in this repository and reviewed with code.

For player-facing information, see the [Game Wiki](game/index.md).

## Start here

- [Current status](status.md) — implemented foundations and known limitations.
- [Roadmap](roadmap.md) — milestone sequence and dependencies.
- [Architecture](architecture/README.md) — module boundaries and system-level rules.
- [World generation](architecture/world-generation.md) — terrain, climate, biomes, and drainage.
- [World sites](architecture/world-sites.md) — environment candidates and meaningful destinations.
- [Structures](architecture/structures.md) — catalog, placement, and missing blueprint work.
- [Playground](architecture/playground.md) — browser viewer and Rust/WASM boundary.
- [Glossary](glossary.md) — shared vocabulary.

## Status language

- **Implemented:** code and tests exist in the current repository.
- **Partial:** a foundation exists, but important behavior or integration is missing.
- **Planned:** design intent only; do not assume it exists in the engine.

Source code and tests are authoritative for implementation. This wiki explains intent, invariants, interfaces, and limitations. If code and documentation disagree, correct the discrepancy in a reviewed change.

## Project principles

- Procedural and deterministic world generation; no AI-generated world art.
- Platform-independent Rust engine with adapters at the edges.
- Server-authoritative gameplay and explicit state transitions.
- Generate reproducible world data on demand; persist player changes and non-regenerable state.
- Bounded memory, bounded work, and measured performance.
- Data-driven presentation: the Playground consumes generic engine output rather than hardcoding individual content types.
- Prefer cohesive Rust modules over premature crates or unnecessary object-oriented abstractions.

[Source repository](https://github.com/DarkLord4EverDev/ChatCraft) · [Issues](https://github.com/DarkLord4EverDev/ChatCraft/issues) · [Pull requests](https://github.com/DarkLord4EverDev/ChatCraft/pulls) · [World Playground](https://darklord4everdev.github.io/ChatCraft/)
