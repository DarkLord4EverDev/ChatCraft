# ChatCraft

ChatCraft is a persistent multiplayer sandbox RPG designed around chat-first interaction. Players explore a shared procedural world, gather resources, craft items, build and claim places, and take part in traditional RPG activities such as quests and turn-based combat.

The project is built from the engine outward. Its first milestones establish a deterministic, platform-independent world foundation; chat platforms, APIs, storage backends, and hosting are adapters around that core.

## Project principles

- **Procedural, not AI-generated:** terrain and maps come from deterministic algorithms.
- **Reproducible worlds:** a seed, coordinates, and generator version define generated content.
- **Server-authoritative gameplay:** the server validates and applies player actions.
- **Persistence by exception:** store player changes and non-regenerable state, not every generated tile.
- **Bounded resource use:** generation, caching, and simulation have explicit limits.
- **Portable core:** game rules do not depend on a chat platform, database, or web framework.
- **Small, reviewable changes:** prefer cohesive modules over speculative frameworks.

## Documentation

The [ChatCraft Technical Wiki](https://darklord4everdev.github.io/ChatCraft/docs/) is the canonical technical reference. It covers architecture, engine internals, world generation, structures, resources, gameplay, the Playground, development workflow, decisions, roadmap, and terminology.

Start with [architecture](docs/architecture/README.md), [current status](docs/status.md), [roadmap](docs/roadmap.md), [contributing](CONTRIBUTING.md), and [coding-agent guidance](AGENTS.md).

## Repository layout

- `engine/` — platform-independent game and world systems.
- `playground/` — thin WebAssembly adapter and browser-based world viewer.
- `docs/` — canonical technical documentation and architecture decisions.
- `.github/` — automation and contribution guidance.

## Getting started

Install stable Rust with rustfmt and clippy:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

Run workload probes with `cargo run --release -p engine --example noise_sampling` and `cargo run --release -p engine --example cache_workload`. Record hardware and toolchain when comparing results.

See the [getting started guide](docs/development/getting-started.md) for Playground and wiki instructions.

## License

No license has been selected yet. Until one is added, the repository should be treated as having no grant of permission beyond the rights provided by applicable law.
