<div class="home-hero technical-hero" markdown>
  <div class="home-hero__copy">
    <div class="hero__eyebrow">ChatCraft · Technical reference</div>
    # How the world works

    Follow the rules that turn a world seed into a game: what is generated, what changes through play, what must be saved, and how every client sees the result.

    <div class="hero__actions">
      [Start with the system model](architecture/README.md)
      [See what exists today](status.md){ .secondary }
    </div>
  </div>
  <div class="home-hero__aside">
    <span class="home-hero__aside-label">The central idea</span>
    <strong>Generate what is repeatable.<br>Save what players change.</strong>
    <span>Keep authority in the rules, not in the interface.</span>
  </div>
</div>

## Follow the system

The documentation follows information through the game. Start with the model, then trace the parts that interest you.

<div class="learning-path" markdown>
  <a class="learning-step" href="architecture/README.md"><span class="learning-step__number">01</span><span class="learning-step__body"><strong>Understand the model</strong><span>How generated facts, mutable state, actions and player views fit together.</span></span><span class="learning-step__arrow">↗</span></a>
  <a class="learning-step" href="architecture/world-generation.md"><span class="learning-step__number">02</span><span class="learning-step__body"><strong>Build a reproducible world</strong><span>Terrain, climate, biomes, drainage and deterministic placement.</span></span><span class="learning-step__arrow">↗</span></a>
  <a class="learning-step" href="architecture/world-sites.md"><span class="learning-step__number">03</span><span class="learning-step__body"><strong>Give the world meaning</strong><span>How environments become destinations, sites and structures.</span></span><span class="learning-step__arrow">↗</span></a>
  <a class="learning-step" href="architecture/chunks-and-regions.md"><span class="learning-step__number">04</span><span class="learning-step__body"><strong>Organize and retain data</strong><span>Spatial storage, bounded caches and the persistence boundary.</span></span><span class="learning-step__arrow">↗</span></a>
  <a class="learning-step" href="architecture/gameplay.md"><span class="learning-step__number">05</span><span class="learning-step__body"><strong>Apply game rules</strong><span>Player intent, validation, state changes and durable outcomes.</span></span><span class="learning-step__arrow">↗</span></a>
  <a class="learning-step" href="architecture/world-rendering.md"><span class="learning-step__number">06</span><span class="learning-step__body"><strong>Present the result</strong><span>How authoritative data becomes maps, summaries and client views.</span></span><span class="learning-step__arrow">↗</span></a>
</div>

## Principles behind the implementation

<div class="principle-grid" markdown>
  <div><span class="eyebrow">01 · Portability</span><strong>Rules before technology</strong><p>Explain inputs, outputs, invariants and algorithms without requiring a particular language, database or hosting model.</p></div>
  <div><span class="eyebrow">02 · Consistency</span><strong>One authoritative result</strong><p>Clients request and display actions; only the authoritative rules decide whether state changes.</p></div>
  <div><span class="eyebrow">03 · Efficiency</span><strong>Bound work to what is needed</strong><p>Generate spatial data on demand, bound caches and schedule simulation around meaningful events.</p></div>
</div>

## Find a reference

<div class="reference-links" markdown>
  <div><strong>Project</strong><span>Implementation status, roadmap and shared vocabulary.</span><a href="status.md">Status</a> · <a href="roadmap.md">Roadmap</a> · <a href="glossary.md">Glossary</a></div>
  <div><strong>Architecture</strong><span>System behavior, algorithms and design boundaries.</span><a href="architecture/README.md">System overview</a> · <a href="architecture/">All topics</a></div>
  <div><strong>Engineering decisions</strong><span>Why important constraints and trade-offs were chosen.</span><a href="decisions/">Decision records</a> · <a href="development/getting-started.md">Contributing</a></div>
</div>

<div class="home-crosslink">Here to explore the game rather than its internals? Open the <a href="game/">Game Wiki</a>.</div>
