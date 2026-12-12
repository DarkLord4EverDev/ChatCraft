# World rendering and map views

## Purpose

Rendering converts world facts into a view people can inspect. It must not become a second source of world truth. A map may simplify, color, aggregate or omit information for readability, but must not alter terrain or invent gameplay facts.

## Viewport model

A map request identifies world identity, absolute origin, width and height, sampling resolution or level of detail, and requested data layers. Every sample is tied to absolute coordinates. Overlapping viewports must agree on shared samples at the same resolution and rule versions.

The current biome-map foundation renders a rectangular row-major viewport. It is useful for inspecting generated biome fields, not a finalized cartographic or gameplay map.

## Levels of detail

A distant view cannot display every underlying tile. LOD should reduce work while preserving large-scale meaning. The current Playground uses deterministic regular-stride sampling at progressively coarser world intervals. This is not statistical aggregation.

A more advanced overview may aggregate biome proportions, elevation ranges, water coverage and content density. LOD must be explicit and deterministic; it changes sampling or aggregation, not the underlying world.

## Layers and overlays

Biome, elevation, hydrology, resources, sites and structures are separate data layers. Each should declare coordinate system, resolution, legend and availability. Overlays should come from canonical world summaries; a renderer must not contain its own placement logic.

## Output and performance

The current renderer produces image data for a bounded viewport. Callers own file output, transport, presentation and caching. Large viewports and simultaneous requests consume memory and CPU. Clients should request visible areas plus a small prefetch margin, bound image caches and discard stale responses.

Current limitations: provisional biome thresholds; globally discontinuous hydrology; resource and mutable player-state layers not integrated into the map overview; incomplete labels, cartographic styling and aggregate statistical LOD.


## Browser GPU presentation

The Playground can use a WebGL 2 textured-tile compositor for cached chunk
images. Each generated chunk image is uploaded once while its bitmap cache
entry is retained, then drawn as a textured quad. Grid lines, sites, structures
and interaction overlays remain on Canvas 2D.

This is a presentation optimization, not GPU world generation. Rust remains
the reference implementation for terrain, climate, biome, hydrology and
placement data. Browsers without WebGL 2 use the Canvas 2D tile renderer.
A future WebGPU compute backend must be designed separately and validated
against the CPU reference before it can generate authoritative world data.
