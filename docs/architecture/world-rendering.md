# World map rendering

## Scope

The rendering module turns deterministic terrain and climate samples into a
biome map suitable for text or image output. It is a presentation layer over
world-generation data. It does not modify chunks, assign gameplay tile IDs,
persist maps, or depend on a chat, web, or graphics platform.

## Biome map

world::BiomeMap::generate(seed, origin, width, height) creates a rectangular
row-major viewport. The first cell is the north-west tile at origin;
increasing x moves east and increasing y moves south. Every cell is classified
using the existing terrain and climate generators and the current provisional
biome thresholds.

Generation is deterministic for the same seed, origin, dimensions, generator
revision, and climate defaults. Adjacent viewports sample absolute world
coordinates, so their shared edges agree without stitching or shared mutable
state.

A single render is limited to 1,048,576 pixels. Zero dimensions, dimensions
that cannot be represented by PNG, pixel-count overflow, and coordinate
overflow are rejected before allocating the map.

## Output formats

- to_ascii() returns one character per tile, with rows separated by newline.
- ascii_legend() describes the glyph mapping.
- encode_png() returns RGB PNG bytes. The palette is an authored display
  convention, not gameplay data or a promise of final art direction.

The caller owns file output, transport, caching, and delivery. The engine
returns bytes and does not write to disk.

## Known limitations

- Biome classification still uses provisional elevation and climate thresholds.
  The map is useful for inspecting generated fields, not a calibrated final map.
- Rivers and drainage are not overlaid yet; the current hydrology solver works
  on caller-provided elevation grids and has no global cross-viewport context.
- There is no zoom pyramid, map-label system, camera abstraction, or client UI.
- PNG encoding allocates a complete RGB buffer and encoded output. The pixel
  limit bounds one operation, but callers should still avoid many concurrent
  large renders.
- Map generation samples every tile independently. It does not reuse cached
  chunks or introduce background jobs.

## Validation

Tests cover deterministic output, adjacent viewport agreement, ASCII dimensions,
PNG signatures, out-of-bounds lookup, invalid dimensions, and world-coordinate
overflow. CI runs these tests with the rest of the engine workspace.
