---
name: kerfwell
description: Give an existing website, product UI or admin panel a premium finish without making it look AI-generated. Audit first, then tighten hierarchy, typography, spacing, colour, depth, motion and states inside the current stack, and verify with screenshots. Premium here means quiet finishing — one spacing rhythm, one type scale, one radius and shadow family, readable contrast, every state answered — not neon, glass or gradients. Ships a Rust checker for the code-provable parts.
license: MIT
compatibility: Any agent that reads SKILL.md files. Optional Rust toolchain to build the checker; screenshots needed to judge the visual finish.
metadata:
  author: ViBAAN
  version: "0.1.0"
  tags: design ui frontend admin premium polish rust
---

# Premium finish: quiet, consistent, deliberate

A premium interface is not a decorated one. It is an interface where
nothing looks accidental: the same spacing rhythm everywhere, type on
one scale, corners from one family, shadows from one family, colour
used sparingly and on purpose, and every control answering the hand
that touches it. Expensive-looking is mostly *consistent*-looking.

The fastest way to ruin it is to reach for the machine defaults:
purple gradients, frosted glass, neon glow, sparkle icons, pill
badges on everything. Those read as generated, not premium. If a
sibling anti-slop skill is available, its rules win over anything
here that would add shine.

## Workflow

### 1. Audit before touching

Render the real pages (home, list, detail, login, admin, one mobile
width) and screenshot them. Read the current stack: framework, CSS
approach, tokens if any. List what already works and must survive —
behaviour, routes, data, brand marks. Premium polish preserves the
product; it does not re-skin it into a different one.

Run the checker for the code-provable findings:

```bash
cargo run --release -- path/to/frontend        # human output
cargo run --release -- --json --min 5 src/     # CI gate
```

It flags spacing off the 4px grid and spacing sprawl, type-scale
sprawl and unreadably small text, radius and shadow sprawl, heavy
shadows, text/background contrast under 4.5:1, hover without focus,
removed outlines, missing disabled states, `transition: all`, motion
without a reduced-motion guard, frosted glass and purple gradients.
Treat its output as the floor, not the verdict: the screenshot
decides whether it *looks* finished.

### 2. Commit to scales, in writing

Before editing components, write the small system down (a tokens file
or DESIGN.md section):

- **Spacing:** one rhythm, 4px base, about 6–8 steps
  (4, 8, 12, 16, 24, 32, 48, 64). Every margin, padding and gap
  comes from it. Optical exceptions are allowed and commented.
- **Type:** one family for UI, at most one display companion. Five
  or six sizes with a clear ratio, line-height tighter as size grows,
  body text at least 15–16px, measure kept readable.
- **Colour:** one ground, one ink, one accent, plus semantic
  success/warning/error. Accent is rationed — primary action, active
  state, links. If everything is accented, nothing is.
- **Radius:** one family — small for controls, medium for cards,
  full only for true pills and avatars.
- **Depth:** two or three elevation levels. Prefer a hairline border
  plus a soft, short shadow over big blurry fog. Depth should be
  felt, not seen.
- **Motion:** 120–240ms, ease-out for entrances, named properties
  only, and a `prefers-reduced-motion` guard. Motion confirms an
  action; it never performs for its own sake.

### 3. Hierarchy pass

One primary thing per screen. Size, weight and space say what
matters before colour does. Align to a grid and keep edges shared:
cards in a row start and end together, table numbers right-align,
labels sit at one distance from their fields. Whitespace is the
cheapest premium material there is — group related things close,
separate groups with clearly larger gaps, and let sections breathe
instead of boxing everything.

### 4. Component pass

Buttons: one primary style, one quiet secondary, destructive kept
distinct; padding from the scale; label verb-first. Cards: consistent
padding, one radius, border or shadow — rarely both loud. Tables
(admin especially): quiet header, row height from the scale, zebra
only if it earns it, actions aligned and labelled. Forms: visible
labels, honest error text next to the field, focus ring you can see
from across the room.

### 5. States pass — where premium is actually felt

Every interactive element answers: hover, focus-visible, active/
pressed, disabled, loading. Every data surface answers: empty,
loading, error, and partial. An empty state that explains the next
step looks finished; a blank box looks broken. Skeletons match the
real layout's shape. Errors say what happened and what to do, in the
product's own words.

### 6. Accessibility floor

Contrast 4.5:1 for text, 3:1 for large text and control boundaries.
Tap targets at least 40px. Focus order follows reading order.
Nothing conveyed by colour alone. These are not compliance chores;
unreadable grey text is the single most common "cheap" tell.

### 7. Verify like a sceptic

Re-screenshot the same pages at the same widths, side by side with
the audit shots. Re-run the checker; findings should fall, and any
remaining one needs a written reason. Check one slow, ugly real case:
long names, empty lists, error from the server, narrow phone. Then
stop. Premium is a finish line, not an endless decoration loop —
when the scales hold and the states answer, ship it and let a human
judge the screenshots.

## What premium is not

- Not dark mode by default, not neon, not glass, not gradients.
- Not more shadows, bigger radii, or animation on everything.
- Not a new font for every section, not five accent colours.
- Not hiding weak content under polish. If the words are vague,
  fix the words; no shadow makes "Supercharge your workflow" true.
