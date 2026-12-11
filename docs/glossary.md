# Technical glossary

| Term | Meaning |
|---|---|
| World seed | Root value used to reproduce generated world content. |
| Generator version | Version of a subsystem's output rules. |
| Tile | Smallest integer-addressed world cell. |
| Chunk | Fixed 64×64 tile grouping in the current design. |
| Region | Logical grouping of 32×32 chunks; it does not imply all chunks are loaded. |
| World coordinate | Absolute tile coordinate independent of chunk origin. |
| Halo | Neighboring sample area supplied to a local algorithm to reduce boundary artifacts. |
| Biome | Environmental classification derived from terrain and climate signals. |
| Hydrology | Modeling of drainage and water features. |
| World site | Meaningful destination such as a settlement, harbor, ruin or natural activity location. |
| Structure | Generated place descriptor with a kind, anchor and footprint; not necessarily a complete building. |
| Candidate | Environment-qualified potential location for generated content. |
| Resource spawn | Reproducible description of a deposit before mutable depletion. |
| Site resource | Mutable deposit owned by a generated world site. |
| Stable identity | Identity based on canonical world inputs rather than display text or request order. |
| Base world data | Regenerable generated information before player modifications. |
| Override | Player-authored change layered over generated base data. |
| LOD | Level of detail; a lower-resolution or aggregated view of the world. |
| Adapter | Boundary that translates an external protocol or data format into a system contract. |
| Server-authoritative | The server validates actions and owns canonical mutable state. |
| Idempotency | A repeated request produces no additional effect after its first successful application. |
| ADR | Architecture Decision Record documenting a durable decision and its trade-offs. |
