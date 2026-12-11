# Decision 0018: deterministic site-owned resource population

## Status

Accepted

## Context

SiteResources provides mutable deposits owned by a WorldSite, but callers still
have to construct every deposit manually. The site kind should determine which
resource types are available, while the site's stable identity should determine
the exact reproducible reserves.

## Decision

- Add SiteResourceCatalog rules mapping site kinds to resource kinds, deposit
  count ranges, reserve ranges, and yield rates.
- Resolve ResourceKindId to gameplay ItemId through the existing explicit
  ResourceItemMap. The world/site content catalog must not depend on item IDs.
- Generate deposit counts and reserve quantities deterministically from the
  WorldSiteId. Re-requesting the same site under the same catalog reproduces
  the same deposits.
- Use a structured 64-bit deposit ID composed of resource kind and ordinal.
  The complete identity remains the pair of site ID and deposit ID.
- Keep generated definitions separate from mutable depletion in SiteResources.
  Persistence restores the mutable state over the deterministic baseline.

## Consequences

Fishing grounds, mineshafts, hunting grounds, ancient groves, oases,
shipwrecks, and ocean monuments receive initial resource associations. The
rules are provisional content data; ecological simulation, fishing conditions,
mine layers, loot tables, regeneration, and durable persistence remain future
work.
