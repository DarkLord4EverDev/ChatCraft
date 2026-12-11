# 0004: Derive independent procedural random streams

- Status: Accepted
- Date: 2026-12-11

## Context

Procedural systems need random variation, but a single shared random sequence
creates accidental coupling. Adding one random draw to vegetation placement
could otherwise alter later structures, resources, or encounters.

## Decision

Derive a deterministic SplitMix64 stream from the world seed and a stable
subsystem stream identifier. Each subsystem owns its identifier and should not
reuse another subsystem's stream. The generator is for procedural content,
not security-sensitive tokens or cryptography.

The stream algorithm and identifiers are part of the generator's compatibility
surface. Changes that alter generated output require a generator-version
decision.

## Consequences

- Generation order does not need to be globally serialized.
- Independent systems can be generated and tested separately.
- Random output can be reproduced from the world seed and stream identifier.
- A future generator version must define how old worlds retain their output.
