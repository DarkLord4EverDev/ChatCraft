# Working on ChatCraft with coding agents

This file is the entry point for AI coding assistants. It describes how to work in
this repository; it does not replace the design documents or contributor review.

## Before changing code

1. Read this file and the root README.
2. Read the architecture overview in docs/architecture/README.md.
3. Read relevant decision records in docs/decisions/.
4. Inspect existing implementation and tests before proposing abstractions.
5. If a requirement is unclear or conflicts with an existing decision, explain
   the conflict and ask rather than silently choosing a direction.

## Project constraints

- Keep game rules and world logic independent of chat platforms, HTTP, databases,
  hosting providers, and presentation layers.
- World generation must be reproducible from explicit inputs: world seed,
  coordinates, and generator version.
- Do not use AI image generation or AI-generated art assets. Maps and previews
  must be rendered from actual procedural world data.
- Do not persist every generated tile by default. Persist player changes and
  state that cannot be reconstructed safely.
- Keep caches and background work bounded; make resource limits observable.
- The server is authoritative. Treat incoming commands as requests to validate,
  not as trusted state changes.
- Keep the initial engine in one crate with cohesive domain modules. Add another
  workspace crate only when independent compilation, reuse, ownership, or a
  dependency boundary provides a concrete benefit.
- Avoid dependencies for functionality that is straightforward to implement and
  test in the standard library.
- Do not introduce platform-specific assumptions into the engine domain.

## Implementation standards

- Follow existing Rust naming, formatting, and error-handling conventions.
- Make invalid states difficult to represent; document invariants at type
  boundaries.
- Keep public APIs small and documented. Add tests for boundary conditions,
  deterministic behavior, and regressions.
- Use checked arithmetic where world-scale coordinates could overflow.
- Keep changes focused. Do not reformat or rename unrelated files.
- Update architecture notes and decision records when a change alters a durable
  project convention.
- Never claim a command, test, benchmark, or CI job passed unless its result was
  observed.

## UI and design work

Before changing the Playground or either Wiki, read
[Design and interface review](docs/development/design-review.md). Treat it as
the project-specific synthesis of the design references: use their methods
selectively, preserve the identity of each surface, and do not install or copy
whole skill collections into the repository.

## Validation

Run the relevant checks before proposing a change:

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace --all-targets

For performance-sensitive work, include a reproducible benchmark and describe
the target hardware and workload. Do not generalize from one machine's results.

## Keeping context useful

- Treat source code and tests as the implementation truth.
- Treat accepted decision records as durable architectural context.
- Keep this file concise; put detailed design material in docs/.
- When completing a task, summarize changed behavior, important decisions,
  validation performed, and known limitations.
- Do not copy this entire file into prompts or repeat the architecture in every
  source file. Link to the relevant document instead.
