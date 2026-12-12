# Hydrology and water features

**Status: Partial implementation.** The engine derives regional runoff from climate water availability and classifies river channels, lakes, wetlands and dry basins. Ocean outlets and closed regional sinks are supported, but catchment flow is not yet transferred between regions; continent-scale continuity and complete lake geometry are not implemented.

## Generation model

Hydrology is a deterministic world-generation system, separate from biome classification and rendering. It consumes terrain elevation, continentalness and the climate humidity proxy. Humidity is a game-friendly water-availability signal, not simulated rainfall or an atmospheric water budget.

The current pipeline is:

1. Sample terrain and humidity on a stable, world-aligned hydrology region.
2. Mark ocean samples as explicit drainage outlets. If a region contains no ocean, use its lowest cell as a deterministic inland terminal sink.
3. Build an acyclic D8 drainage graph with priority-flood depression conditioning.
4. Convert humidity into per-sample runoff contribution. Ocean samples contribute no land runoff.
5. Accumulate upstream runoff in deterministic topological order along the drainage graph.
6. Classify land samples as river, lake, wetland, dry basin or no visible water feature.
7. Let the renderer display those classifications without making them gameplay state.

River channels emerge from accumulated upstream water, so a dry local climate can still carry a river when wetter upstream areas contribute enough runoff. Lakes form where a sufficiently deep depression has enough mean catchment water availability, or where a closed inland sink collects sufficient runoff from a sufficiently wet catchment. Humid, flowing lowlands can become wetlands; deep depressions without enough water remain dry basins.

## Current feature semantics

- **River:** accumulated upstream runoff crosses the channel threshold.
- **Lake:** a depression has sufficient local water availability, or a closed inland sink collects sufficient runoff and water availability.
- **Wetland:** humidity and accumulated runoff both exceed their thresholds.
- **Dry basin:** a meaningful depression or terminal inland sink does not meet lake conditions.
- **Ocean:** identified from continentalness and used as an explicit drainage outlet; it is distinct from inland water features.

These are regional classifications, not complete hydrological geometry. River width/order, lake level and shoreline, delta/estuary geometry, seasonal flow, groundwater and water depth remain future work. Thresholds are provisional and need large-area distribution calibration.

## Boundaries and continuity

The generic `DrainageGrid::new` primitive retains its perimeter-outlet behavior for compatibility. The water-generation path instead supplies ocean cells as explicit outlets. If a 256×256 region contains no ocean, its lowest cell becomes a terminal inland sink. This avoids treating every region edge as a real outlet, but the chosen sink may still be an artifact of the region boundary.

The renderer samples fixed, world-aligned 256×256 hydrology regions and caches their results, which prevents viewport-dependent water-feature changes inside a region. It does **not** yet pass outflow and accumulated inflow between neighboring regions, so it cannot guarantee continent-scale river continuity or correct global drainage divides.

The world is also still represented by the current unbounded 2D coordinate grid. A later finite-planet topology must define seam and pole adjacency before hydrology can claim planet-wide basin continuity.

## Determinism and versioning

The drainage algorithm and water-feature rules are independently versioned. Generation is a pure function of seed-derived terrain/climate samples, region coordinates, configuration and algorithm versions. It does not consume mutable random state or modify terrain. Changes to runoff, thresholds, routing, tie-breaking or outlet semantics must update the relevant version and deterministic fixtures.

## Next work

- Define region-to-region boundary flow and catchment accumulation without inventing a terminal sink at every processing window.
- Resolve closed basins, spill points, lake levels and shorelines at basin scale.
- Calibrate water availability and feature thresholds across many seeds and large map areas.
- Add river order/width and coastal delta/estuary features after connectivity is authoritative.
- Adapt drainage adjacency to finite wraparound planet topology.
