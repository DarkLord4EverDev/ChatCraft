# World resources

## Two distinct layers

1. **Procedural descriptors** are reproducible outputs describing resource kind and location. They do not own depletion.
2. **Runtime state** tracks remaining quantities and gathering outcomes. It must be retained while active and persisted before safe eviction.

Resource kind identifiers and inventory item identifiers are separate domains. An explicit mapping connects them.

## Tile resource placement

Placement derives from world seed, absolute tile coordinates, resource kind, configuration, and placement version. Independent hashing makes results independent of chunk request order and avoids perturbing terrain/climate random streams.

Current rules include placement density, deposit unit bounds, and fixed yield per gathered unit. This is not a complete geology model and is not fully conditioned on elevation, biome, caves, or structures.

## Site-owned deposits

Sites can own deterministic deposits generated from stable site identity and a site-resource generation version. Runtime site-resource state tracks mutable reserves. The complete identity is owning site ID plus deposit ID.

Gathering is location-aware: the character must be at the owning site. The domain transition validates reward insertion before consuming the deposit, so a failed inventory operation does not partially deplete it.

## Persistence requirements

Regeneration resets runtime depletion unless saved state is restored. A future persistence layer must store depletion, associate it with stable identities, restore it before exposing a reloaded site, make gathering transactional/idempotent, and define migration when generator versions change.

## Playground

Resource markers and summaries must come from an engine-owned chunk overview. Browser code must not reproduce placement rules or invent locations. Prefer grouped counts and representative coordinates over one UI row per tile-level spawn.
