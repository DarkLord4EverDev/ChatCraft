# Architecture

## Current shape

ChatCraft is a modular Rust monolith. Keep cohesive responsibilities in a small
number of crates and extract new crates when a boundary has a concrete reason
to exist.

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

## Workspace boundaries

- chatcraft-core owns stable foundational types such as world identity and
  integer coordinates. It should remain lightweight and infrastructure-free.
- chatcraft-worldgen owns deterministic procedural algorithms and depends on
  chatcraft-core for shared world types.
- Future crates should be introduced when ownership, compilation, reuse, or
  dependency boundaries make the split valuable. Avoid placeholder crates.

## World model

The world is an integer tile grid grouped into chunks and, later, regions. The
initial chunk edge is 64 tiles. This is a working convention to benchmark, not
a permanent storage-format guarantee.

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

The workspace contains foundational world identity and coordinate types plus
the first world-generation crate. Current generation provides deterministic
random streams, an engine-owned noise interface, a FastNoise Lite adapter, and
a prototype multi-scale terrain signal. See world-generation.md for the
implementation contract and known limitations.
