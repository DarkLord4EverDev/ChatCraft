# 0005: Organize the engine with Rust-first domain modules

- Status: Accepted
- Date: 2026-12-11

## Context

The initial implementation split foundational types and world generation into
separate crates before the engine's wider boundaries were established. The
project also needs a repository layout that is easy to navigate without
introducing a directory for every planned subsystem.

## Decision

Use a flat workspace layout with top-level crate directories. Keep the initial
implementation in a top-level `engine/` crate using Cargo's conventional
`engine/src/` source layout.

Organize engine code by domain and responsibility. For example, world
generation belongs under `engine::world::generator`, while world identity and
coordinates belong under `engine::world`.

Follow idiomatic Rust rather than imposing class-based OOP or functional
programming constraints. Prefer concrete data types, explicit ownership,
composition, focused modules, and ordinary functions. Use traits, generics,
and dynamic dispatch when they provide a real abstraction or extension point.

Create additional workspace crates only when independent compilation, reuse,
ownership, or dependency boundaries justify them. Do not add placeholder
crates or empty subsystem directories.

## Consequences

- The repository has no `crates/` wrapper directory.
- Cargo's conventional `src/` layout remains in use inside each crate.
- Related functionality stays close without unnecessary crate boundaries.
- The engine remains independent of platform adapters and infrastructure.
- Modules can be extracted into separate crates later if a concrete need
  emerges.
