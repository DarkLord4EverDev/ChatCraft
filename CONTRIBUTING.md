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

## Fast local feedback

Run the narrowest checks that cover the code you changed:

- Engine behavior:
  
      cargo test -p engine
      cargo clippy -p engine --all-targets -- -D warnings

- WASM adapter:

      cargo fmt --manifest-path playground/wasm/Cargo.toml -- --check
      cargo clippy --manifest-path playground/wasm/Cargo.toml --all-targets -- -D warnings
      cargo test --manifest-path playground/wasm/Cargo.toml --all-targets

- Browser modules:

      node --input-type=module --check < playground/site/app.js
      node --input-type=module --check < playground/site/gpu-renderer.js
      node --input-type=module --check < playground/site/compute-benchmark.js
      node --input-type=module --check < playground/site/worker.js

## Full validation before merging

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace --all-targets
    cargo fmt --manifest-path playground/wasm/Cargo.toml -- --check
    cargo clippy --manifest-path playground/wasm/Cargo.toml --all-targets -- -D warnings
    cargo test --manifest-path playground/wasm/Cargo.toml --all-targets

The Playground workflow additionally checks browser module syntax, builds the
WASM release target, generates browser bindings, and assembles the static site.
Documentation changes are validated separately with a strict MkDocs build.
Rust checks are skipped for documentation-only pull requests, but the CI
workflow still reports a completed check.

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
