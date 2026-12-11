# Gameplay overview

**Status: Early engine foundations.** ChatCraft is intended to combine open-ended sandbox play with traditional RPG progression, using chat-first interaction. The engine foundations are being built before platform-specific chat or server adapters.

## Characters and locations

A character has a stable engine identifier, an inventory, and a discrete world location. The current location model can identify either a chunk or a specific world site.

Tile coordinates remain useful internally for world generation and spatial calculations, but the intended player-facing model is travel between meaningful destinations rather than tile-by-tile movement.

## Inventory

The engine has a bounded inventory with registered item definitions and stack limits. Insert, remove, and transfer operations are designed to be all-or-nothing.

The item definition model currently contains an item identifier and maximum stack size. Player-facing names, descriptions, icons, rarity, equipment slots, and complete item metadata have not yet been added.

## Gathering

Resource gathering is an implemented engine foundation. Deposits have finite reserves, and gathering validates the inventory reward before consuming the resource. Site-owned deposits require the character to be at the owning site.

This does not yet constitute a complete gathering experience: tools, skills, cooldowns, permissions, progression, and durable depletion persistence remain future work.

## Not yet available

The following are planned game systems, not current playable features:

- crafting recipes and production chains;
- equipment, stats, classes, and character progression;
- turn-based combat, enemies, and boss encounters;
- NPC dialogue, schedules, shops, and services;
- quests, objectives, and quest rewards;
- player building and structure ownership;
- multiplayer territories, guilds, trading, and shared-world rules;
- durable player and world-state persistence.

These systems will be documented here as their rules and content are implemented. The [Technical Wiki](../../index.md) explains engine architecture and development status.
