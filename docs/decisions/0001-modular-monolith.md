# 0001: Start with a modular monolith

- Status: Accepted
- Date: 2026-12-11

## Context

ChatCraft needs clear boundaries between world generation, game rules,
persistence, rendering, application orchestration, and platform adapters.
Creating a crate for every planned subsystem before those boundaries are
understood would add manifests and dependency management without proving the
design.

## Decision

Start with a flat Rust workspace layout and one `engine` crate. Organize
functionality into domain modules and nested submodules. Extract a subsystem
into its own crate only when it has a stable interface and a concrete reason
to be independently compiled, tested, reused, or owned.

Keep the domain independent of platform and infrastructure concerns.

## Consequences

- The initial workspace remains easy to build and navigate.
- Boundaries are expressed in APIs and dependency direction before crate count.
- Future extraction remains possible without committing to a premature
  microservice or plugin architecture.
- Contributors should resist placeholder crates and speculative abstractions.
