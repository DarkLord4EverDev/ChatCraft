# Chunk and region model

## Coordinate hierarchy

The world uses integer tile coordinates. A chunk contains 64×64 tiles and a
region groups 32×32 chunks (2,048×2,048 tiles). These dimensions are initial
engine conventions and remain revisable until workload and storage benchmarks
justify freezing them.

Coordinate conversion uses Euclidean division and remainder. This is important
for negative coordinates: tile -1 belongs to chunk -1 at local tile 63, and
chunk -1 belongs to region -1 at local chunk 31. Truncating division is not
correct for this grid.

All coordinate-origin calculations that can overflow return `None` rather
than wrapping.

## Chunk base data

A chunk's base tile data is represented by a palette:

- Each distinct `TileId` appears once in the palette.
- Each tile stores a packed palette index.
- The index width is the minimum number of bits needed for the palette.
- Packed indices are stored in 64-bit words and may cross word boundaries.
- Palette encoding is selected only when its palette and index payload is
  smaller than storing all tile IDs directly as 16-bit values.

A chunk containing one tile kind uses one bit per index. A high-cardinality
chunk falls back to direct 16-bit tile IDs when palette overhead would make it
larger. The comparison uses payload lengths and does not include allocator
metadata or spare vector capacity. This is an in-memory representation, not yet
a durable binary file format.

The tile ID is an engine-level identifier. A tile catalog and the conversion
from continuous terrain/climate samples into gameplay tile kinds are separate
follow-up work; the chunk container does not invent those rules.

## Player modifications

Player changes are stored separately from base tile data as a sorted sparse
list of local tile index and replacement tile ID. Reads prefer an override and
fall back to base data. Setting a tile back to its base value removes the
override.

This keeps generated/base content distinct from player-authored state and
provides a natural boundary for future persistence. The in-memory override
container is not a promise about the eventual on-disk encoding.

## Region grouping

A region is currently a coordinate grouping, not a loaded 1,024-chunk object.
The model maps any chunk coordinate to a region coordinate and a local slot,
and maps a region-local slot back to a chunk coordinate.

No region allocation, loading, saving, compression, or cache policy is
implemented in this milestone. Those decisions belong to later storage and
memory-management work.

## Deferred decisions

- Durable region file format, versioning, checksums, and atomic writes.
- Compression algorithm and region/chunk record layout.
- Tile catalog, tile metadata, and terrain-to-tile conversion.
- Chunk cache, eviction, pinning, and concurrent load deduplication.
- Cross-chunk structures and world-generation halos.
- Whether 64×64 chunks and 32×32-chunk regions remain optimal after benchmarks.
