# Hydrology generation

## Drainage conditioning

DrainageGrid uses a deterministic priority-flood traversal. Every perimeter
cell in the supplied elevation window is an outlet. Interior cells receive a
downstream parent when first reached by the flood, so the resulting graph is
acyclic even across flat terrain and closed depressions.

The solver exposes downstream indices, conditioned spill elevations,
depression depths, local upstream flow accumulation, and a thresholded
drainage mask. Depression depth is an input for future lake classification;
this solver does not create lake bodies, shorelines, water surfaces, or water
biomes. River masks do not determine visual width.

## Scale and boundaries

This is a finite-window primitive, not yet a complete region hydrology
pipeline. All perimeter cells are outlets, and accumulation excludes inflow
from outside the window. Running it independently on adjacent chunks will not
produce a globally continuous river network.

The next integration step must define a stable, world-aligned hydrology sample
grid and region boundary contracts. Neighboring region requests must share
identical boundary samples and route boundary outflow into downstream regions.
Only after that integration should river and lake features feed
SiteCandidateGenerator for fishing grounds, river settlements, and lakeside
sites.

## Determinism and compatibility

DRAINAGE_ALGORITHM_VERSION identifies the conditioning and routing algorithm.
Results depend only on dimensions and supplied elevations; no random stream is
consumed and terrain is not mutated.
