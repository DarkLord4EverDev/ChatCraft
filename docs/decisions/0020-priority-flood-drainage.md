# Decision 0020: condition drainage depressions with priority flood

## Status

Accepted

## Context

The original D8 solver routed only to strictly lower neighbors. Closed
depressions and flat terrain therefore became sinks, fragmenting drainage
networks before region-scale routing could be introduced.

## Decision

- Treat the finite input window perimeter as explicit outlets.
- Use deterministic priority-flood traversal to assign every interior cell a
  downstream parent and conditioned spill elevation.
- Expose depression depth separately from original terrain elevation.
- Accumulate flow in reverse visitation order, because every parent is visited
  before its child.
- Version the algorithm independently from terrain and climate generation.
- Keep lake classification, world-aligned region sampling, cross-region flow,
  and rendering out of this change.

## Consequences

Closed pits and flats no longer terminate the local drainage graph. Depression
depth provides a quantitative signal for future lake classification. Flow
accumulation remains local to the supplied window and must not be presented as
global upstream flow until region boundary inflows are implemented.
