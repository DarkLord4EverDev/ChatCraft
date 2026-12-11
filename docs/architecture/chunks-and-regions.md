# Spatial partitioning: chunks and regions

**Status: Implemented in memory; durable storage is not implemented.**

## Purpose

The world is logically unbounded, but generation, caching, inspection and persistence need bounded units of work. Chunks and regions provide that organization without requiring the entire world to be loaded.

Current working dimensions: one chunk is 64 by 64 tiles; one region groups 32 by 32 chunks. These are current design values, not immutable guarantees.

## Coordinate model

World positions use signed integer tile coordinates. Chunk coordinates identify fixed-size areas. Region coordinates group fixed-size collections of chunks.

For chunk width C:

    chunk(x) = floor(x / C)
    local(x) = x - chunk(x) * C

The floor-based definition matters for negative positions. With a width of 64, world tile -1 belongs to chunk -1 at local position 63. Truncating division toward zero is incorrect. Origin and extent calculations must detect overflow rather than wrap.

## Base data and modifications

A chunk contains regenerable base data and may have sparse player changes layered over it. Reading a location first checks for a player override; otherwise it uses generated base data. Returning a location to its base value removes the override.

The current in-memory representation uses a palette when repeated values make it smaller, and direct identifiers when palette overhead would be larger. This is an optimization, not a required wire or file format. Other implementations may use different representations while preserving logical behavior.

## Region grouping

A region is a coordinate grouping, not a promise that all of its chunks are allocated or loaded. Asking for a region must not force creation of every chunk inside it.

A region may later become a unit for file storage, streaming, hydrology continuity or bulk operations. Those responsibilities need explicit lifecycle and failure rules before being coupled to the grouping.

## Generation and boundaries

A chunk is generated from absolute coordinates and explicit rule versions. Neighboring chunks must agree at shared positions. Algorithms needing neighborhood context must request a defined halo rather than treating chunk edges as world boundaries.

Structures and water flow may cross chunk boundaries. Ownership and continuity must be defined globally even when computation is requested one chunk at a time.

## Persistence requirements

A future durable format must define logical records and stable identifiers, schema and generator-version metadata, corruption detection, compression and framing, atomic writes and recovery, migration rules, and separation of regenerable base data from player modifications. The current region model does not implement file loading, saving, compression, checksums or migrations.
