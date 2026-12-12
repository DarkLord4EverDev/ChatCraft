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

Seed and coordinate navigation; drag-to-pan, wheel zoom and touch pinch zoom; chunk grid and viewport-aware rendering; biome layer and one unified world-location overlay; on-demand chunk inspection; bounded client caches; and shareable URLs.

Location discovery is on demand when a chunk is inspected; the client does not scan every visible chunk for all content. The Rust/WASM adapter gathers candidate data from the requested chunk and its eight neighbors, then returns only locations owned by the requested chunk. A bounded candidate-chunk cache avoids repeating nearby sampling work.

## Client responsibilities

The client may cache immutable generated summaries and image results. It must not treat cached data as authoritative mutable player state. It should bound memory and prefetch, identify requests by world and view revision, discard obsolete responses, handle failures without blocking navigation and render unknown location kinds using generic metadata. Location markers show logical destinations only; they do not imply building geometry or layouts.

## Current delivery choice

The published Playground currently runs the Rust world engine in a browser through WebAssembly and is deployed as a static GitHub Pages site. Cached map tiles are composited with WebGL 2 when available; Canvas 2D remains the fallback and draws interaction overlays. These are replaceable delivery choices, not requirements of the world model. Build and deployment procedures belong in the developer reference.


## Performance diagnostics

The Playground includes an opt-in **Stats for nerds** panel inspired by video-player diagnostics. It reports the active map presentation backend, display refresh sampling, last map redraw duration, GPU tile draw calls, viewport resolution and device-pixel ratio, visible/cached chunks, approximate bitmap and texture memory, worker queue depth, generated chunk count, worker-reported chunk generation time, request round-trip latency, and current world coordinates.

The panel is opened from a small icon inside the map, uses a translucent click-through overlay so map gestures remain available, and includes a one-tap copy action for the complete readout. The panel is diagnostic rather than a benchmark: display refresh is sampled while the panel is open, map redraw time measures the JavaScript-side redraw submission path, worker generation time comes from the worker's own timer, request round-trip includes queue and message overhead, and memory figures are estimates based on decoded RGBA dimensions. Browser GPU privacy controls may hide renderer identifiers. No telemetry is transmitted or persisted.


## Benchmark suites

The opt-in Benchmark panel provides two separate suites. The **Deep** suite measures end-to-end map generation, cache behavior, navigation and redraws. Navigation steps must actually change the view and settle visible chunks before a scenario is marked complete; the rapid-input workload deliberately ends at a different position so a fully coalesced sequence cannot masquerade as a no-op success.

The **CPU / GPU Lab** records a machine-readable JSON report. It measures real Rust/WASM cartographic chunk generation in the worker (including renderer construction and worker message round-trip), then compares a deterministic pixel shader workload implemented in JavaScript and WebGL 2 at the same dimensions and iteration count. WebGL command-submission time is reported separately from GPU execution time. Hardware GPU time is reported only when the EXT_disjoint_timer_query_webgl2 extension is available and valid; otherwise it is explicitly unavailable rather than inferred from JavaScript timing. The shader comparison is synthetic and is not a claim that world generation itself currently runs on the GPU.

Reports include browser/device context, frame-interval median/p95/max and missed-frame thresholds during the suite, bitmap/GPU texture estimates, and JavaScript heap snapshots when the browser exposes them. Copy report copies JSON for later comparison. No telemetry is sent or persisted. The browser cannot provide portable CPU/GPU power draw, temperature, or total physical memory measurements; those remain outside this suite.


The CPU / GPU Lab uses a 12-render warm-up followed by 120 measured Rust/WASM chunk renders; warm-up samples are excluded from steady-state statistics. Its frame-pacing observation runs for 30 seconds after the compute workloads and can be stopped early. When WebGL timer queries are unavailable, the lab uses a GPU fence to measure command-completion wall latency; this includes queueing and synchronization and is never labelled as pure GPU execution time.


## WASM benchmark methodology (v3)

The CPU / GPU Lab uses a fixed spatial set of 30 world coordinates and repeats that exact set in the same order for four measured passes (120 renders by default). Twelve warm-up renders use separate coordinates and are excluded from measured statistics. Each sample records its pass, coordinate index, world X/Y, elapsed time, and PNG byte length. The JSON report also includes per-coordinate distributions across passes and per-pass distributions across coordinates.

This design helps distinguish repeatably expensive coordinates from broad run-to-run slowdowns. Compare a coordinate's timings across passes: consistently high timings suggest coordinate-dependent workload cost; a pass where many coordinates rise together suggests system scheduling, thermal/power state, or another run-wide influence. These are diagnostic clues, not proof of a particular cause.

The measured call is the complete Rust/WASM `render_cartographic_chunk` operation, including cartographic generation and PNG encoding. It is not a pure terrain-generation timer. The worker's sample timer measures the synchronous call duration; worker total and message round-trip are reported separately. Repeated passes may benefit from engine-internal caches, so pass order is retained rather than combining all samples into one unexplained average.

When WebGL timer queries are unavailable, a GPU fence reports command-completion wall latency, including queueing and synchronization; it is not pure GPU execution time. Fence and query readiness are polled with a task-queue timer rather than animation-frame callbacks, avoiding intentional refresh-rate quantization, though scheduler delays can still affect wall latency.


## Hydrology profiling and cache behavior

Cartographic render diagnostics separate terrain/climate sample preparation, hydrology-region elevation sampling, drainage solving, pixel coloring plus cached river lookups (excluding separately timed region construction), and PNG encoding. The WASM lab records these phase timings for each fixed-coordinate render, along with river-region cache hits, misses, evictions and builds. These are cumulative per-renderer deltas for the individual render call; phase timers are diagnostic and can have small measurement overhead.

The river-mask cache is a bounded LRU with a 32-region capacity. Each 256 × 256 boolean mask is shared through reference-counted storage between the renderer cache and the current chunk's region lookup table, avoiding a full mask clone on cache hits. At one byte per boolean, the maximum mask payload is approximately 2 MiB, excluding container overhead. The capacity is chosen to retain the benchmark's 18-region land working set plus warm-up entries; it is not an unbounded cache. Cache hit/miss and eviction counters are included so real workloads can validate or challenge this sizing.

The CPU / GPU Lab frame-pacing report also records the synchronous JavaScript map draw duration separately from animation-frame intervals. A long frame interval with a short draw duration points to scheduling or waiting outside the measured draw call; a long draw duration identifies work inside the map's JavaScript rendering path. Neither metric alone measures GPU execution time.
