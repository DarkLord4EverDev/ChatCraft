# Documentation maintenance

## Source of truth

Documentation lives in `docs/` and is published with MkDocs Material. GitHub Pages serves it at `/ChatCraft/docs/`; the Playground remains at the project root.

Code and tests define implemented behavior. Documentation records purpose, invariants, boundaries, examples, decisions, and limitations.

## When documentation must change

Update docs in the same pull request when a change adds or changes a public API, deterministic output, generator version, coordinate rule, persistence semantic, identity, content kind, gameplay activity, adapter response, Playground behavior, or architectural boundary.

For a new system document status, inputs/outputs, invariants, dependencies, failure modes, tests, performance constraints, and known omissions. Clearly label planned and partial behavior.

## Architecture Decision Records

Use numbered files in `docs/decisions/`. Each ADR should state status (proposed, accepted, superseded, deprecated), context, decision, consequences, and meaningful alternatives. Supersede old decisions rather than silently rewriting history.

## Validation

CI runs `mkdocs build --strict`, which checks navigation and internal links. Keep navigation entries and Markdown links relative to `docs/`.
