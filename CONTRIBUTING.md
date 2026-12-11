# Contributing

Thanks for taking an interest in ChatCraft. The project is early-stage, so clear
reasoning and small changes are more useful than large speculative additions.

## Before opening a pull request

- Check the README and relevant architecture notes.
- Search existing issues and pull requests for related work.
- For substantial changes, discuss the design before implementation.
- Keep pull requests focused on one concern and explain why the change belongs.

## Rust conventions

- Use stable Rust and the toolchain declared in rust-toolchain.toml.
- Prefer clear names and ordinary Rust idioms over clever abstractions.
- Document public APIs and non-obvious invariants.
- Avoid unnecessary dependencies and broad public APIs.
- Prefer domain modules and concrete Rust types; introduce traits and generics when they solve a real boundary or reuse problem, not by default.
- Add tests for behavior, edge cases, and regressions.
- Keep platform integration outside the engine domain.

## Required checks

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace --all-targets

All three checks run in GitHub Actions for pushes and pull requests.

## Pull request expectations

A useful pull request description includes:

1. What changed — describe behavior, not just files.
2. Why — link the issue or explain the motivation.
3. Design impact — mention API, persistence, determinism, or compatibility.
4. Validation — list commands run and their actual outcomes.
5. Follow-up work — identify deliberate omissions; do not hide unfinished
   behavior behind placeholders.

Avoid bundling unrelated cleanup with functional changes. Update documentation
when behavior or a durable design decision changes.
