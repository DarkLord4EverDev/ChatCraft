# Design and interface review

This document defines how design and frontend skills are applied to ChatCraft. It
is a practical review standard, not a requirement to install every referenced
tool or to make every surface look alike.

## Product character comes first

ChatCraft has three related but distinct interface surfaces:

| Surface | Primary job | Design priority |
| --- | --- | --- |
| World Playground | Explore and inspect a deterministic generated world | Map clarity, direct manipulation, useful controls, responsive canvas, observable generation |
| Game Wiki | Help players understand the world and play the game | Readability, discoverability, useful examples, clear player-facing language |
| Technical Wiki | Explain system logic so another developer can reproduce it in any language | Information architecture, precise diagrams, legible algorithms, cross-linking and technical reading comfort |

Keep shared brand cues coherent, but do not force the same layout, density,
navigation, or component treatment onto all three surfaces. A map viewer is a
tool; a wiki is a reading environment.

The project already has a dark forest-green visual language in the Playground
and a slate/teal Material theme in the Wikis. Evolve those deliberately rather
than replacing them with a generic SaaS template. The user's preference is
polished and visually interesting, but not cluttered.

## Design process

For any meaningful new screen or redesign:

1. **Understand the task.** Identify the audience, the page's primary job, the
   real content and the important user actions. Read the relevant product and
   architecture docs before inventing interface concepts.
2. **Audit before editing.** Inspect the existing implementation, responsive
   states and interactions. Record what works and what is confusing. Preserve
   working behavior, content and the existing stack unless there is a clear
   reason to change them.
3. **Set a visual direction.** Write a short design plan: palette, typography,
   layout, hierarchy, interaction and one distinctive product-specific detail.
   Use a small token set rather than arbitrary per-component values. Check that
   the direction fits ChatCraft rather than a generic dashboard or landing page.
4. **Build with restraint.** Spend visual emphasis on the information or
   interaction that matters most. Remove decoration that does not clarify
   content, hierarchy or feedback.
5. **Critique and refine.** Review the result against the brief and the quality
   checks below. Fix the highest-impact problems first; do not polish small
   details while navigation, hierarchy, accessibility or responsive behavior is
   broken.
6. **Verify in a real browser.** When the environment permits, capture
   before/after screenshots and test the actual page at desktop and narrow mobile
   widths. Exercise important interactions, keyboard access, loading, empty and
   error states. Do not report visual or interaction checks that were not
   actually run.

For small fixes, use the relevant parts of this process without creating ceremony.

## Visual direction and craft

- Ground visual choices in the world, systems and audience of ChatCraft. Prefer a
  memorable, relevant focal point over many competing effects.
- Use deliberate typography, spacing, alignment and content width. Establish
  hierarchy through size, weight, grouping and whitespace before adding more
  containers.
- Keep layout density appropriate to the task: the Playground may be
  information-dense; wiki pages should support sustained reading without hiding
  useful detail.
- Use cards when they represent meaningful groups, not as the default wrapper
  for every section. Avoid repetitive card grids, decorative gradients,
  arbitrary icon tiles, excessive rounded corners and ornamental eyebrow labels.
- Avoid generic generated-page patterns: interchangeable hero layouts,
  gradients without meaning, identical cards nested inside cards, excessive
  uppercase micro-labels, decorative metadata and motion on every element.
  These are warnings, not absolute bans; retain them when they have a clear
  product reason.
- Motion should explain a state change or guide attention. Respect
  prefers-reduced-motion; avoid distracting, non-user-triggered animation.
- Use real content and meaningful examples. Do not fabricate player statistics,
  world data, telemetry, ratings, locations or feature availability to make a
  page look populated.
- Do not use AI-generated art or imagery. World maps and previews must come from
  the actual procedural engine. Clearly label any hand-authored SVG or other
  illustration as illustrative when it is not generated world data.
- Keep visual effects affordable on mobile and modest hardware. Avoid effects
  that impair map interaction, scrolling, text contrast or rendering performance.

## Accessibility, interaction and responsive quality

Review each relevant item; not every item applies to every page.

- Use semantic landmarks, logical heading order, descriptive link text and
  programmatic labels for controls.
- Ensure all meaningful interactions work with a keyboard and have visible
  focus. Do not make pointer gestures the only way to pan, zoom, select or
  operate a control.
- Give icon-only controls accessible names. Hide decorative graphics from
  assistive technology; provide useful text alternatives for meaningful images
  and diagrams.
- Announce asynchronous status, loading completion and actionable errors
  without flooding screen readers with repeated updates.
- Maintain readable contrast, text sizing, line length and spacing. Do not rely
  on color alone to distinguish map layers or states.
- Support narrow screens, zoomed text, touch input and safe-area insets where
  needed. Prevent horizontal overflow and accidental scroll capture.
- Respect reduced-motion preferences. Keep controls large enough to operate and
  avoid hover-only information.
- Give images intrinsic dimensions; lazy-load non-critical imagery when
  appropriate.
- Keep URLs and browser history aligned with shareable or navigable state. Use
  actual links for navigation.
- Make loading, empty, unavailable and error states useful: explain what
  happened and what action is available.

## Surface-specific checks

### World Playground

- The map is the main content; controls and overlays should support it without
  obscuring important terrain.
- Preserve the Rust/WASM engine as the source of world data. Never recreate
  world generation in browser JavaScript.
- Keep generation asynchronous and non-blocking. Avoid unbounded work, duplicate
  requests and unnecessary full-world scans.
- Keep seed, coordinates, zoom and other shareable view state reproducible
  through the URL where appropriate.
- Test pointer, keyboard and touch interactions, including pan, zoom, recenter,
  chunk inspection and layer toggles.
- Verify loading and failure feedback, stale-request handling, canvas sizing and
  narrow-screen layout.
- Do not show resource, site or structure markers unless the engine exposes
  grounded data for them.

### Game Wiki

- Write for players. Explain what a feature does, how it behaves and what a
  player can do.
- Do not expose implementation jargon or present planned mechanics as available
  gameplay.
- Prefer examples, diagrams and concise tables when they improve understanding.
  Avoid repeating the same facts across many pages.

### Technical Wiki

- Explain concepts, algorithms, data flow, invariants, state transitions and
  trade-offs independently of a programming language or framework.
- Use diagrams and pseudocode to clarify relationships, not as decoration.
- Keep navigation predictable and pages scannable; use tables for comparisons
  and callouts only for genuinely important notes.
- Mark implemented, partial and planned behavior accurately. Keep the Game Wiki
  and Technical Wiki distinct.

## Review methods and how to use the named references

Use these references as methods and lenses. Do not treat every opinionated
style preset as a mandatory project-wide rule.

| Reference | Apply it to ChatCraft |
| --- | --- |
| Frontend Design (Anthropic) | Establish a product-specific visual direction before coding; choose typography, color and layout intentionally; critique generic defaults. |
| Taste Skill | For redesigns, inspect the existing page first, preserve what works, define a coherent system, and verify the finished page in a browser. |
| Taste Skill Classics | Use a named style such as minimalist or high-end visual design only when a task calls for that direction. Do not blend several presets by default. |
| Impeccable | Use critique to assess hierarchy and usability; use audit/harden thinking for accessibility, responsive behavior, edge cases and polish. Prioritize concrete user impact. |
| AI Design Skills | Use its brief-to-structure and visual-system planning approach when creating a new surface. Keep the plan specific to the actual page. |
| Vercel Web Design Guidelines | Use as the recurring interface quality checklist for accessibility, focus, forms, motion, typography, images, performance, navigation, touch and theming. |
| Playwright Skill | Use real browser automation for repeatable interaction and responsive checks when a browser/test environment is available. Prefer assertions over screenshot-only confidence. |
| Awesome Design Skills and TypeUI | Browse for a relevant design-system reference when a surface needs a deliberate visual direction. Select one coherent direction; do not import a large catalogue or let a preset override product needs. |

The references are upstream resources, not runtime dependencies. Their rules can
evolve; this document records the stable project decisions that should survive
those updates.

## Review checklist

Before merging a meaningful UI change, confirm:

- [ ] The change solves a clear user task and fits the identity of its surface.
- [ ] Existing behavior and content that already work have been preserved.
- [ ] Hierarchy, spacing, typography and navigation are coherent.
- [ ] The page works at desktop and narrow mobile widths without unintended overflow.
- [ ] Keyboard, focus, touch and screen-reader behavior are considered for changed interactions.
- [ ] Loading, empty and error states are clear where applicable.
- [ ] Reduced motion and contrast have been considered.
- [ ] No fabricated product/world data or misleading placeholder imagery was introduced.
- [ ] Relevant browser checks and automated tests were run, or their absence is stated.
- [ ] Documentation and screenshots reflect the actual implemented behavior.

## Upstream references

- [Anthropic Frontend Design](https://github.com/anthropics/skills/tree/main/skills/frontend-design)
- [Leonxlnx Taste Skill](https://github.com/Leonxlnx/taste-skill)
- [Leonxlnx Taste Skill Classics](https://github.com/Leonxlnx/taste-skill-classics)
- [Impeccable](https://github.com/pbakaus/impeccable)
- [AI Design Skills](https://github.com/elayadesign/ai-design-skills)
- [Vercel Agent Skills](https://github.com/vercel-labs/agent-skills)
- [Playwright Skill](https://github.com/lackeyjb/playwright-skill)
- [Awesome Design Skills](https://github.com/bergside/awesome-design-skills)
- [TypeUI Design Skills](https://www.typeui.sh/design-skills)
