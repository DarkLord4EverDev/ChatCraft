# Architecture

## Current shape

ChatCraft is planned as a modular Rust monolith. Start with cohesive modules
inside a small workspace and extract crates only when ownership, compilation,
or dependency boundaries make the split valuable.

The dependency direction should remain inward:

    platform adapters (chat, HTTP, CLI)
                  |
             application
                  |
           game and world domain
                  |
         foundational domain types

Storage and rendering are adapters around domain data. Core rules must not
depend on a particular database, chat provider, web framework, or renderer.

## World model

The world is an unbounded integer tile grid grouped into chunks and, later,
regions. The initial chunk edge is 64 tiles. This is a working convention to
benchmark, not a permanent storage-format guarantee.

Generated content should be a pure function of explicit inputs:

    world seed + generator version + coordinates + parameters
                                  |
                           generated data

Independent generation systems should use stable, separately derived random
streams. A change to resource placement should not unexpectedly change
continent shapes or unrelated structures.

Use multiple scales and signals for terrain rather than treating one noise
function as a complete world generator. Candidate techniques include gradient
noise, fractal combinations, domain warping, cellular patterns, climate fields,
and drainage-based rivers. Select implementations through representative
benchmarks and deterministic tests; do not choose a library based on a single
headline speed claim.

## Persistence

Generated terrain should be reproducible and generated on demand. Persistence
should primarily capture player edits and non-regenerable state: construction,
depletion, ownership, discoveries, inventories, quests, and other gameplay
state.

A future region format should define versioning, checksums, compression, safe
writes, and recovery before it is treated as durable. Do not couple the domain
model to an unproven binary layout.

## Runtime and concurrency

The simulation should be event-driven and scheduled, not a global high-frequency
tick for every entity. Active locations can receive detailed simulation while
inactive locations use lazy or coarse-grained time updates.

Caches need explicit memory budgets, bounded work queues, dirty-state handling,
and safe eviction. Prefer immutable snapshots and narrow synchronization over
a single global world lock. Validate these constraints with measurements as the
runtime takes shape.

## Interaction and authority

Chat commands are an input protocol, not game logic. Parse them into typed
actions, validate them in the application/domain layer, and return structured
results that adapters can render for their platform.

The server owns authoritative state. Critical state changes need transaction
boundaries, idempotency, and version checks when persistence is introduced.

## Current implementation

The first crate contains only stable foundational concepts: world seeds and
integer tile/chunk coordinates. Storage, generation, simulation, rendering,
networking, and gameplay systems will be introduced when their contracts can
be tested end to end.
