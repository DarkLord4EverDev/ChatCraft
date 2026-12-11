# ChatCraft Technical Wiki

This is the language- and stack-independent reference for how ChatCraft works internally. It explains system logic, conceptual models, algorithms, data flow, guarantees and trade-offs. It is not a Rust guide or a tour of the repository. A reader should be able to reproduce compatible behavior using another language, database, runtime or hosting stack.

For player-facing explanations, see the [Game Wiki](game/index.md).

## Start here
- [System overview](architecture/README.md)
- [World generation](architecture/world-generation.md)
- [Hydrology](architecture/hydrology.md)
- [World sites](architecture/world-sites.md)
- [Structures](architecture/structures.md)
- [Chunks and regions](architecture/chunks-and-regions.md)
- [Resources](architecture/resources.md)
- [Gameplay](architecture/gameplay.md)
- [Rendering](architecture/world-rendering.md)
- [Status](status.md) and [roadmap](roadmap.md)

## What belongs here

Document conceptual models, inputs and outputs, state transitions, language-neutral algorithms, invariants, identity, determinism, compatibility, failure behavior, concurrency, versioning and trade-offs. Language-specific types, modules, source paths, dependencies and build commands belong in the developer reference.

## Status language
- **Implemented:** behavior exists and is tested in the current project.
- **Partial:** a foundation exists, but important rules, integration or guarantees are missing.
- **Planned:** design intent only; do not assume it exists.

The technical model describes system contracts. Implementation and tests establish current behavior. If they differ, document the gap.
