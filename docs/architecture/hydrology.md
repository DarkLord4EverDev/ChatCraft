# Hydrology and water features

**Status: Partial implementation.** The engine now derives regional runoff from climate water availability and classifies river channels, lakes, wetlands and dry basins. Drainage remains window-local; continent-scale basin continuity, explicit lake surfaces and a complete water cycle are not implemented.

## Generation model

Hydrology is a deterministic world-generation system, separate from biome classification and rendering. It consumes terrain elevation, continentalness and the climate humidity proxy. Humidity is a game-friendly water-availability signal, not simulated rainfall or an atmospheric water budget.

The current pipeline is:

1. Sample terrain and humidity on a stable, world-aligned hydrology region.
2. Build an acyclic D8 drainage graph with priority-flood depression conditioning.
3. Convert humidity into per-sample runoff contribution. Ocean samples contribute no land runoff.
4. Accumulate upstream runoff in deterministic topological order along the drainage graph.
5. Classify land samples as river, lake, wetland, dry basin or no visible water feature.
6. Let the renderer display those classifications without making them gameplay state.

River channels emerge from accumulated upstream water, so a dry local climate can still carry a river when wetter upstream areas contribute enough runoff. Lakes require both a meaningful depression and sufficient local water availability. Humid, flowing lowlands can become wetlands; deep depressions without enough water remain dry basins.

## Current feature semantics

- **River:** accumulated upstream runoff crosses the channel threshold.
- **Lake:** a depression exceeds the depth threshold and local water availability is sufficient.
- **Wetland:** humidity and accumulated runoff both exceed their thresholds.
- **Dry basin:** a meaningful depression does not meet the lake or wetland conditions.
- **Ocean:** identified from continentalness and kept distinct from inland water features.

These are regional classifications, not complete hydrological geometry. River width/order, lake level and shoreline, delta/estuary geometry, seasonal flow, groundwater and water depth remain future work. Thresholds are provisional and need large-area distribution calibration.

## Boundaries and continuity

The priority-flood primitive still treats the perimeter of its input window as an outlet. The renderer samples fixed, world-aligned 256×256 hydrology regions and caches their results, which prevents viewport-dependent river changes inside a region. It does **not** yet pass outflow and accumulated inflow between neighboring regions, so it cannot guarantee continent-scale river continuity or correct global drainage divides.

The world is also still represented by the current unbounded 2D coordinate grid. A later finite-planet topology must define seam and pole adjacency before hydrology can claim planet-wide basin continuity.

## Determinism and versioning

The drainage algorithm and water-feature rules are independently versioned. Generation is a pure function of seed-derived terrain/climate samples, region coordinates, configuration and algorithm versions. It does not consume mutable random state or modify terrain. Changes to runoff, thresholds, routing, tie-breaking or outlet semantics must update the relevant version and deterministic fixtures.

## Next work

- Define region-to-region boundary flow and catchment accumulation without treating every processing window as a true outlet.
- Resolve closed basins, spill points and lake levels as basin-level features rather than per-sample approximations.
- Calibrate runoff and feature thresholds against many seeds and large map areas.
- Add river order/width and explicit lake shorelines after basin connectivity is authoritative.
- Adapt the topology to the agreed finite wraparound planet model.
