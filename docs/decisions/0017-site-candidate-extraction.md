# Decision 0017: derive site candidates from terrain and hydrology

## Status

Accepted

## Context

The initial WorldSite placement API accepted caller-supplied candidate anchors
with biome and water metadata. This kept site rules independent of terrain, but
left the environment-to-candidate boundary unimplemented.

## Decision

- Add SiteCandidateGenerator as a world-generation adapter that samples
  terrain, climate, biome classification, and drainage to create candidate
  anchors for a requested chunk.
- Sample one candidate per 8x8 tile block to keep placement density independent
  of individual tile count.
- Use a one-chunk halo around the requested chunk for a 3x3-chunk D8 drainage
  window. River context comes from flow accumulation, ocean depth from the
  current elevation field, and coastal shallow-water context from adjacent
  ocean biome samples.
- Do not infer lakes from drainage sinks. Lake/oasis candidates require a
  future explicit lake model.
- Keep candidate extraction separate from SiteCatalog and SiteGenerator.
  Applications compose the candidate generator with the site placement rules.

## Consequences

This provides a real terrain-to-site candidate path but is not yet a
continent-scale hydrology solution. A local 3x3 drainage window can still
produce chunk-edge inconsistencies and must eventually be replaced by
region-scale hydrology with a defined halo/continuity contract. Candidate
spacing and thresholds are provisional and require distribution and
performance measurements before balancing site rarity.
