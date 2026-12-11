# Resources

<div class="page-intro">Resources are gathered from finite deposits. The current system establishes the basic rules for collecting a reward without consuming a deposit when the character cannot carry it.</div>

<div class="status status--partial">Partial gathering foundation</div>

## The gathering transaction

<div class="process-flow resource-flow" markdown>
<div class="process-step"><span class="step-index">01</span><strong>Find a deposit</strong><p>Locate a resource at a world position or supported site.</p></div>
<div class="process-step"><span class="step-index">02</span><strong>Request a quantity</strong><p>The character asks to gather a specific amount.</p></div>
<div class="process-step"><span class="step-index">03</span><strong>Check both limits</strong><p>Validate the available reserve and inventory capacity.</p></div>
<div class="process-step"><span class="step-index">04</span><strong>Apply the reward</strong><p>Add the matching item to the character's inventory.</p></div>
<div class="process-step"><span class="step-index">05</span><strong>Reduce the deposit</strong><p>Consume the same quantity from the finite reserve.</p></div>
</div>

!!! success "One complete result"
    The reward and deposit reduction succeed together. If the character cannot carry the reward, the deposit is not consumed. A failed attempt must not leave a partial result.

Some deposits belong to particular world sites. A character must be at the appropriate site to gather from those deposits.

<figure markdown="span">
  ![Stylized ChatCraft landscape](../../assets/images/game-world.svg){ width="520" height="300" }
  <figcaption>Illustrative world artwork placeholder; resource locations and distributions are not shown.</figcaption>
</figure>

## What is not finalized

The player-facing resource catalogue, names, descriptions, rarity, biome distribution, tools, skills, yields and balance values are still being designed. Current generated deposits are a foundation, not a final list of available materials.

Depleted deposits do not yet have complete durable persistence across world reloads. As the system develops, this page will document each resource, where it can be found, how to gather it and what it is used for.
