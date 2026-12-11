# Bounded world-data caching

**Status: Partial implementation.** The current cache is an in-memory least-recently-used cache with protections for dirty and actively referenced entries. It is not a persistence layer and does not provide background loading.

## Purpose

The world is larger than the amount of data that should remain resident in memory. A cache keeps recently used chunks available while allowing unused, safely reconstructible data to be released. Unsaved player changes must never be discarded merely to satisfy a memory target.

## Entry state

Each cached chunk has a coordinate identity, estimated memory cost, last-use position in the eviction order, dirty flag and active-use reference count or equivalent pin.

A pinned entry is in active use and cannot be evicted. A dirty entry cannot be evicted until the application confirms its changes have been saved.

## Budget and accounting

The cache has a configured memory budget and estimates the memory owned by each chunk. This is not process resident memory: allocator metadata, indexes, locks and unrelated runtime overhead may be excluded.

When a chunk grows or shrinks, the cache must be informed so its estimate remains useful. External mutation cannot be assumed to update accounting automatically.

## Eviction

When over budget, evict the least-recently-used entry that is both clean and unpinned. Continue until within budget or no eligible entry remains.

If all entries are dirty or pinned, retain them and report budget overage. Never silently discard protected state. The application must release references, save dirty entries, apply backpressure or accept temporary overage.

A newly inserted entry should be protected during its insertion pass. An entry larger than the budget may remain resident but must be reported as over budget.

## Concurrency and duplicate loads

Different chunks should be independently accessible; unrelated operations should not require one global world lock. Two requests for the same missing coordinate should eventually share one in-flight load rather than generate duplicate copies.

The current cache does not implement asynchronous loading or duplicate-load suppression. A future loader needs explicit cancellation, failure propagation, retry and ownership rules.

## Validation

Tests should cover repeated access, eviction order, dirty protection, pinning, oversized entries, budget overage, concurrent access and duplicate requests. Memory claims must distinguish estimated cache-owned bytes from process memory.
