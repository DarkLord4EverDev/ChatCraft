# Resources

**Status: Partial gathering foundation.** ChatCraft has deterministic resource-spawn descriptors and runtime resource deposits. The full player-facing resource catalog and balanced world distribution have not yet been finalized.

## How resources work

The engine separates three concepts:

1. **Resource kind** identifies a generated deposit type.
2. **Item kind** identifies what can be placed in a character's inventory.
3. **Runtime deposit state** tracks the remaining quantity after gathering.

An explicit mapping connects resource kinds to item identifiers. Generated placement is deterministic, while depletion is mutable runtime state.

Some deposits are associated with world sites and have stable site/deposit identities. Gathering validates the inventory reward before consuming deposit units, so a failed inventory operation does not partially deplete the deposit.

## Current limitations

There is not yet a canonical, player-facing named resource catalog with finalized descriptions, rarity, biome distribution, tools, yields, or balance values. Current placement rules are configurable foundations, not final game balance.

Resource depletion also needs durable persistence. Recreating runtime state from procedural generation alone would restore the original deposit and lose previous gathering.

## Future content

As the content model is implemented, this page should document each resource's identity, where it can be found, how it is gathered, what it produces, and which gameplay systems use it. Do not treat illustrative examples as available resources until they are registered in the canonical catalog.

See the [Technical Wiki's resource reference](../../architecture/resources.md).
