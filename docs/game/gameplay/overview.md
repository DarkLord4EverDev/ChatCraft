# Gameplay overview

<div class="page-intro">ChatCraft is being built as a chat-first sandbox RPG: open-ended world activities alongside traditional RPG progression. This page separates the foundations represented in the engine from the complete player experience that is still being built.</div>

<div class="status status--partial">Early gameplay foundations</div>

## The intended rhythm of play

<div class="process-flow gameplay-flow" markdown>

<div class="process-step"><span class="step-index">01</span><strong>Choose a character</strong><p>Start with an identity, inventory and current location.</p></div>
<div class="process-step"><span class="step-index">02</span><strong>Find a destination</strong><p>Choose a meaningful world area or a generated site.</p></div>
<div class="process-step"><span class="step-index">03</span><strong>Take an action</strong><p>Interact with a deposit or, as systems grow, other site activities.</p></div>
<div class="process-step"><span class="step-index">04</span><strong>Keep the result</strong><p>Successful actions update character and world state consistently.</p></div>

</div>

This is the intended gameplay shape, not a claim that a complete travel, chat or progression interface is already available.

## Foundations in place

<div class="capability-grid" markdown>

<div class="capability-card"><div class="capability-card__top"><span class="eyebrow">Character model</span><span class="status status--partial">Foundation</span></div><strong>Identity and location</strong><p>The model can represent a character and associate it with a world area or a specific site. A complete travel experience and player-facing location interface remain in development.</p></div>
<div class="capability-card"><div class="capability-card__top"><span class="eyebrow">Inventory rules</span><span class="status status--implemented">Implemented foundation</span></div><strong>Bounded, atomic item changes</strong><p>Inventory has limited slots and per-item stack limits. Add, remove and transfer operations either succeed completely or leave the inventory unchanged.</p></div>
<div class="capability-card"><div class="capability-card__top"><span class="eyebrow">Gathering rules</span><span class="status status--partial">Partial</span></div><strong>Deposits and rewards</strong><p>A successful gathering action reduces a deposit and adds its reward. If inventory capacity is insufficient, the deposit is not consumed.</p></div>

</div>

## Inventory

Each slot holds one kind of item, up to that item's stack limit. Items can be added, removed and transferred through validated operations. The complete item catalogue and player-facing item descriptions have not yet been finalized.

## Gathering

Deposits have limited quantities. A successful gathering action adds its reward to the character's inventory while reducing the deposit. If the inventory cannot accept the reward, the deposit is not consumed.

Gathering tools, skills, cooldowns, permissions, progression and persistent depletion across world reloads are not yet complete.

## Still to come

| System | Current state |
|---|---|
| Crafting and production | Planned |
| Equipment, attributes and classes | Planned |
| Turn-based combat and enemies | Planned |
| NPC dialogue, shops and services | Planned |
| Quests, objectives and rewards | Planned |
| Player building and structure ownership | Planned |
| Territories, guilds and trading | Planned |
| Durable character and world-state persistence | Planned |

As these systems become playable, this guide will explain their rules, choices and interactions from the player's perspective.
