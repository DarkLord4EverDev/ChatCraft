# Decision 0007: in-memory chunk cache lifecycle

## Status

Accepted

## Context

An unbounded collection of generated chunks would allow memory use to grow
with world exploration. The engine needs an explicit cache lifecycle before
durable region storage is designed.

## Decision

Use a single-owner ChunkCache with a configurable estimated-byte budget,
least-recently-used eviction, shared per-chunk handles, and explicit dirty
tracking. Outstanding handles pin entries. Dirty entries cannot be evicted
until the application confirms persistence and marks them clean.

Newly inserted entries are protected during their insertion pass. If older
protected entries prevent the budget from being met, the cache reports the
over-budget condition instead of discarding data. The cache does not perform
persistence, asynchronous loading, or duplicate-load suppression. Callers
refresh byte accounting after edits that change vector capacities.

The initial LRU implementation scans the map for an eligible victim. Keep
this simple until workload benchmarks demonstrate that eviction lookup is a
bottleneck. A repeatable cache workload example provides fill, hit, and
eviction measurements.

## Consequences

The cache provides an in-memory ownership boundary without introducing an
async runtime or a global world lock. Its byte estimate excludes allocator
and cache-index overhead, so it is not an RSS cap. A future storage layer must
define when dirty chunks can safely become clean.
