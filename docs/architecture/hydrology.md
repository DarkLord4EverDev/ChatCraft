# Hydrology and water features

**Status: Partial implementation.** The project has local drainage analysis and provisional river context. It does not yet have globally continuous hydrology, explicit lake generation or a complete water cycle.

## Purpose

Hydrology turns terrain elevation into a connected description of where water can flow and collect. Other systems consume these facts; they must not infer water features solely from biome names.

## Local drainage model

The current local algorithm uses a priority-flood process over a rectangular elevation window:
1. Treat every perimeter cell as an outlet.
2. Visit the lowest reachable frontier cell first.
3. When an unvisited neighbor is reached, assign its downstream parent and conditioned spill elevation.
4. Record the difference between conditioned and original elevation as depression depth.
5. Accumulate upstream contribution in deterministic order.
6. Apply an explicit accumulation threshold to derive a provisional drainage mask.

Assigning a downstream parent when first reached creates an acyclic graph, including over flat areas and closed depressions.

Outputs include downstream relationships, conditioned spill elevations, depression depths, local flow accumulation and a thresholded mask. The algorithm does not create lake surfaces, shorelines, water depth, river width or rainfall.

## Boundaries and continuity

The perimeter of the supplied window is treated as an outlet. Flow entering from outside is not included. Independently analyzing neighboring chunks therefore cannot guarantee that rivers line up or upstream accumulation is globally correct.

A world-scale implementation needs a stable world-aligned hydrology grid and boundary contract. Adjacent processing windows must use identical shared samples, and outflow crossing one region boundary must become inflow to the next. The system must define neighboring context and recomputation when terrain rules change.

Current three-by-three-chunk context reduces local edge artifacts but does not establish continent-scale continuity.

## Lakes and water features

Depression depth can help identify possible lake basins, but a depression alone is not a lake. Lake classification needs explicit size, containment, spill, water-level and connection rules. Lake-dependent oasis placement must wait until those rules exist.

Ocean, shallow ocean, deep ocean and river context are distinct facts. A rule requiring a river must test river context, not simply a swamp or forest biome.

## Determinism and next requirements

Drainage results depend on the supplied elevation window and algorithm version. The process is deterministic and does not consume random values or modify terrain. Changing outlet rules, neighbor ordering, tie-breaking or accumulation semantics changes output and should change the algorithm version.

Next: stable world-aligned sampling, region-to-region boundary flow, explicit lake rules, calibrated river thresholds and multi-region test fixtures.
