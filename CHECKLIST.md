# Premium finish checklist

Tick in order. Anything unticked needs a written reason, not silence.

## Audit
- [ ] Screenshots taken: home, list, detail, login, admin, mobile
- [ ] Current stack and tokens read; behaviour to preserve listed
- [ ] Checker run; findings recorded as the baseline

## Scales (written down before component edits)
- [ ] Spacing: 4px base, 6–8 steps, used everywhere
- [ ] Type: ≤2 families, 5–6 sizes, body ≥15px
- [ ] Colour: ground, ink, one accent, semantic trio; accent rationed
- [ ] Radius: one family (control / card / pill)
- [ ] Depth: 2–3 elevations, hairline border + soft short shadow
- [ ] Motion: 120–240ms, named properties, reduced-motion guard

## Hierarchy
- [ ] One primary action per screen
- [ ] Shared edges; aligned cards, tables, labels
- [ ] Grouping by space first, boxes last

## Components
- [ ] Buttons: primary / quiet / destructive, verb-first labels
- [ ] Cards: one padding, one radius, quiet depth
- [ ] Tables: quiet header, aligned numbers and actions
- [ ] Forms: visible labels, inline honest errors, clear focus ring

## States
- [ ] Hover, focus-visible, active, disabled, loading on controls
- [ ] Empty, loading, error, partial on every data surface
- [ ] Skeletons match real layout shape

## Accessibility
- [ ] Text contrast ≥4.5:1, large text/boundaries ≥3:1
- [ ] Tap targets ≥40px; focus order = reading order
- [ ] Nothing conveyed by colour alone

## Verify
- [ ] Same screenshots retaken, compared side by side
- [ ] Checker re-run; remaining findings justified in writing
- [ ] Ugly cases checked: long text, empty data, server error, phone
- [ ] No neon, glass, purple gradient or sparkle crept back in
- [ ] Human judges the screenshots before it ships
