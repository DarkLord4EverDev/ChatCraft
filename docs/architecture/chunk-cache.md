# Chunk cache

## Ownership and concurrency

ChunkCache is a bounded in-memory index keyed by ChunkCoord. Cache metadata
has single-owner mutation semantics. Applications that share it between
threads can put the cache behind a lock; each chunk is independently protected
by an Arc<RwLock<Chunk>>, so locking one chunk does not lock unrelated chunks.

A returned ChunkHandle is a pin: while any handle exists, automatic eviction
and explicit removal leave that entry in place. Keep handles short-lived.

## Memory accounting

The budget measures estimated chunk-owned bytes: the inline Chunk value and
the capacities of palette/direct tile storage, packed indices, and sparse
overrides. It excludes allocator metadata, HashMap buckets, Arc and lock
allocations, and cache bookkeeping. It is not a process-RSS limit.

Because callers can mutate chunks through handles, call refresh_size after
edits that can grow or shrink owned vectors. The cache cannot observe those
mutations automatically. Call mark_dirty when a player edit changes chunk
state, and only call mark_clean after the application has durably persisted it.

## Eviction and dirty state

Least-recently-used, clean, unpinned entries are evicted first. A dirty entry
is protected until the application confirms persistence and calls mark_clean.
The cache does not persist data and marking clean does not perform a write.

Newly inserted entries are protected during that insertion's eviction pass.
If older protected entries prevent the budget from being met, insertion is
accepted and reports over_budget = true; protected data is never silently
discarded. The application must release handles, persist and mark clean, or
apply backpressure. An item larger than the budget is retained and reported
over budget rather than being silently discarded.

Eviction currently scans the entry map to find the least-recently-used
eligible entry. This is deliberately simple for the initial cache; benchmark
realistic workloads before replacing it with a more complex index.

Duplicate coordinates are rejected rather than replacing a live entry.
Asynchronous generation/loading and duplicate-load suppression are deferred
until a loader lifecycle exists. This cache introduces no background tasks.

## Workload benchmark

Run the repeatable workload with:

    cargo run --release -p engine --example cache_workload

It reports initial fill, cache-read, and insert/eviction throughput, plus the
estimated retained bytes. Compare runs on the same machine and toolchain.
The example is a workload probe, not a substitute for representative game-server
load tests or a process-memory measurement.
