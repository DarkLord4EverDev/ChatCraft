# Glossary

| Term | Meaning |
|---|---|
| World seed | Root value from which deterministic generation streams are derived. |
| Generator version | Version of a procedural subsystem's output rules. |
| Tile | Smallest integer-addressed world cell. |
| Chunk | Fixed 64×64 tile grouping. |
| Region | Logical grouping of 32×32 chunks; not proof all chunks are allocated. |
| World coordinate | Absolute tile coordinate, independent of chunk origin. |
| Chunk coordinate | Integer coordinate identifying a chunk in the infinite grid. |
| Halo | Neighboring sample area supplied to local algorithms to reduce edge artifacts. |
| Biome | Classification derived from terrain and climate signals. |
| Hydrology | Drainage and water-feature modeling. |
| World site | Meaningful destination such as a settlement, harbor, ruin, or natural activity location. |
| Structure | Built/landmark descriptor with a kind, anchor, and footprint; not yet a complete blueprint. |
| Candidate | Environment-qualified potential placement anchor. |
| Resource spawn | Reproducible resource descriptor before mutable depletion. |
| Site resource | Mutable deposit owned by a generated world site. |
| Stable identity | Identity based on canonical world inputs, not display text or request order. |
| Base terrain | Regenerable procedural world data before player modifications. |
| Override | Sparse player change layered over generated base data. |
| LOD | Level of detail; changes sampling density or aggregation for distant views. |
| WASM | WebAssembly used to run the Rust engine in a browser. |
| Adapter | Boundary translating external protocols/formats into engine calls. |
| Server-authoritative | Server validates actions and owns canonical mutable state. |
| ADR | Architecture Decision Record documenting a durable decision and trade-offs. |
