# Documentation rules

## Two audiences, two wikis

### Game Wiki

The Game Wiki is for players. It explains what exists in the game, how locations and systems behave, what players can do and what rules or limitations they encounter.

It must not require knowledge of engine internals. Avoid generation algorithms, coordinate implementation, storage formats, source paths, code terminology and infrastructure explanations. Describe gameplay in player-facing language.

### Technical Wiki

The Technical Wiki explains internal game-system logic in a language- and stack-independent way. It should be detailed enough that an independent developer could reproduce compatible behavior without this repository's language, libraries, frameworks or deployment setup.

Explain concepts, data relationships, inputs and outputs, state transitions, algorithms, invariants, identity, determinism, failure behavior, concurrency expectations, versioning and trade-offs. Do not turn system pages into source-code tours. Avoid language-specific types, module names, dependency lists and file paths unless a short implementation note is genuinely useful. Put build instructions and repository-specific contribution details in the developer reference.

## Technical page structure

For substantial systems, document the relevant parts of this outline: purpose and status; conceptual model; inputs, outputs and state ownership; rules and state transitions; language-neutral algorithm or pseudocode; identity, determinism and versioning; invariants and failure behavior; boundary cases and concurrency; examples or test vectors; trade-offs; known limitations.

Prefer clear explanations over filling a template mechanically.

## Reproducibility standard

Do not claim independent reproducibility when important details are implicit. Specify canonical input encoding, ordering, tie-breaking, numeric precision, random derivation, rounding, version behavior and expected outputs wherever they affect results.

If exact compatibility is not guaranteed, say so and identify what remains unspecified. Never treat a language's default hash, map ordering, integer overflow or floating-point behavior as an unstated cross-language contract.

## Accuracy and status

- **Implemented:** behavior exists and is tested in the current project.
- **Partial:** a foundation exists but integration, rules or guarantees remain incomplete.
- **Planned:** design intent only.

Do not describe planned features as playable or provisional parameters as final balance. If intended behavior and current implementation differ, document the discrepancy explicitly.

Update docs in the same change when system behavior, identity, versioning, deterministic output, public contracts, persistence semantics or gameplay rules change. ADRs explain durable decisions and alternatives; they do not replace current system explanations. CI runs a strict MkDocs build.
