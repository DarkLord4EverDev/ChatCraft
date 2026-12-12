# World Playground as a system client

## Purpose

The World Playground is an inspection client for generated world data. It is not the game itself and does not own world-generation, placement or gameplay rules. It exercises the same world contracts through a different presentation surface.

## Data flow

1. The user chooses a world seed and view.
2. The client requests visible chunk data at the required sampling resolution.
3. A background worker performs expensive work so interaction remains responsive.
4. The client draws returned map samples and overlays.
5. Selecting a chunk requests its consolidated content summary.
6. Stale results are discarded when the user changes the world or view.

A worker is a responsiveness strategy, not a game rule. Another client may use threads, tasks, processes or asynchronous requests.

## Current capabilities

Seed and coordinate navigation; drag-to-pan, wheel zoom and touch pinch zoom; chunk grid and viewport-aware rendering; biome layer and generic site/structure overlays; on-demand chunk inspection; bounded client caches; and shareable URLs.

Site and structure discovery is on demand when a chunk is inspected; the client does not scan every visible chunk for all content.

## Client responsibilities

The client may cache immutable generated summaries and image results. It must not treat cached data as authoritative mutable player state. It should bound memory and prefetch, identify requests by world and view revision, discard obsolete responses, handle failures without blocking navigation and render unknown content kinds using generic metadata.

## Current delivery choice

The published Playground currently runs the Rust world engine in a browser through WebAssembly and is deployed as a static GitHub Pages site. Cached map tiles are composited with WebGL 2 when available; Canvas 2D remains the fallback and draws interaction overlays. These are replaceable delivery choices, not requirements of the world model. Build and deployment procedures belong in the developer reference.
