# kerfwell — Design Polish Skill + Rust UI Checker

**A design-polish agent skill and dependency-free Rust CLI checker for premium UI, web design, and admin panels — without making them look AI-generated.**

Give an existing website, product UI, or admin panel a premium finish.

Premium here is quiet: one spacing rhythm, one type scale, one radius
and shadow family, readable contrast, and every interactive state
answered. Not neon, not frosted glass, not purple gradients. A
finished interface is mostly a *consistent* one: nothing looks
accidental.

kerfwell has two parts:

- a **skill** (`SKILL.md`) — a workflow a coding agent (or a human)
  follows to audit a real interface, commit to small design scales,
  and polish hierarchy, components, states, and accessibility inside
  the current stack, verifying with screenshots;
- a **checker** (`src/main.rs`) — a small, dependency-free Rust CLI
  that scans source files for the parts of the finish that code can
  prove, so regressions are caught before anyone looks at a page.

## Status

Early release, version 0.1.0. The skill workflow and the checker
work today — the bundled fixtures and the test suite show the
expected output — but rule names, thresholds, and output format may
still change between versions. Install is from source (see below);
there is no packaged binary release yet. The checker is a heuristic
floor, not a design verdict: read
[Limitations](#limitations--read-before-trusting-a-clean-run)
before trusting a clean run.

In short: a **design-polish skill** for the judgement calls, plus a
**dependency-free Rust checker** for the parts code can prove. Neither
replaces looking at the real, rendered page.

## What's inside

| File | What it is |
|---|---|
| `SKILL.md` | The polish workflow: audit, scales, hierarchy, components, states, accessibility floor, screenshot verification |
| `CHECKLIST.md` | The same finish as a tick-list |
| `src/main.rs` | The Rust checker (no dependencies) |
| `fixtures/cheap.css` | A deliberately unfinished stylesheet: 10 findings |
| `fixtures/finished.css` | A quiet, consistent stylesheet: 0 findings |

## Requirements

- Rust 1.78 or newer (stable) to build the checker. No crates are
  downloaded; the checker uses only the standard library.
- For the skill: any coding agent that reads `SKILL.md` files, plus a
  way to screenshot the real pages. The checker alone needs neither.

## Build and install

Clone this repository, then from its root:

```bash
cargo build --release          # binary at target/release/kerfwell
cargo test                     # run the test suite
```

Or install the binary into Cargo's bin directory:

```bash
cargo install --path .
kerfwell --help
```

You can also run it without installing:

```bash
cargo run --release -- path/to/frontend
```

## Usage

```bash
kerfwell path/to/frontend                  # scan a directory tree
kerfwell src/app.css src/admin.html        # scan specific files
kerfwell --json src/                       # machine-readable findings
kerfwell --min 5 src/                      # CI gate: fail at 5+ findings
```

Directories are scanned recursively for `.css`, `.scss`, `.html`,
`.htm`, `.tsx`, `.jsx`, `.ts`, `.js`, `.vue`, and `.svelte` files.
`node_modules`, `target`, and hidden directories are skipped, and a
file reached twice is only scanned once.

Example — the bundled unfinished fixture:

```console
$ kerfwell fixtures/cheap.css
fixtures/cheap.css [spacing-off-grid] 3 spacing values off the 4px grid (e.g. 13px) — pick one rhythm
fixtures/cheap.css [type-too-small] font-size 11px is below readable body size
fixtures/cheap.css [shadow-heavy] 1 shadow offsets/blurs over 40px — depth should be quiet, not fog
fixtures/cheap.css [contrast-low] text/background contrast 2.56:1 is under the 4.5:1 reading floor
fixtures/cheap.css [state-focus-missing] hover styling with no focus style — keyboard users get no answer
fixtures/cheap.css [state-outline-removed] outline removed with no focus-visible replacement
fixtures/cheap.css [motion-transition-all] transition: all animates layout accidents too — name the properties
fixtures/cheap.css [motion-no-reduced] motion present with no prefers-reduced-motion guard
fixtures/cheap.css [cheap-glass] frosted glass surface — premium depth is border, shadow and spacing, not blur
fixtures/cheap.css [cheap-purple-gradient] purple gradient — the fastest way to look machine-made
10 finding(s) in 1 file(s)
```

The finished fixture is quiet:

```console
$ kerfwell fixtures/finished.css
0 finding(s) in 1 file(s)
```

### Exit codes

| Code | Meaning |
|---|---|
| `0` | No findings, or fewer than `--min` |
| `2` | Findings at or above `--min` (default `--min 1`) |
| `1` | Usage or I/O error (unknown option, missing path, bad `--min`) |

## What the checker flags

| Rule | Trigger |
|---|---|
| `spacing-off-grid` | 3 or more spacing values off the 4px grid |
| `spacing-sprawl` | More than 12 distinct spacing values |
| `type-sprawl` | More than 7 distinct font sizes |
| `type-too-small` | A font size under 12px |
| `radius-sprawl` | More than 4 distinct border radii |
| `shadow-heavy` | A shadow offset or blur over 40px |
| `shadow-sprawl` | More than 10 separate shadows |
| `contrast-low` | Text/background hex pair in one rule under 4.5:1 |
| `state-focus-missing` | Hover styling with no focus styling |
| `state-outline-removed` | `outline: none` with no `focus-visible` replacement |
| `state-disabled-missing` | Buttons present but no disabled state anywhere |
| `motion-transition-all` | `transition: all` |
| `motion-no-reduced` | Motion with no `prefers-reduced-motion` guard |
| `cheap-glass` | `backdrop-filter` with blur |
| `cheap-purple-gradient` | A purple/violet linear gradient |

Spacing, type, and radius values are read from CSS declarations
(including longhands such as `padding-left` and `row-gap`) and from
Tailwind arbitrary values such as `p-[13px]`, `text-[15px]`, and
`rounded-[7px]`.

## Limitations — read before trusting a clean run

The checker is a heuristic text scanner, not a CSS parser and not a
renderer. It is the floor, not the verdict: whether a page *looks*
finished is judged from screenshots, per `SKILL.md`.

Known blind spots and possible false alarms:

- Only `px` values are measured. `rem`, `em`, percentages, `calc()`,
  CSS variables, and camelCase CSS-in-JS properties (`fontSize`,
  `paddingTop`) are not checked. Standard Tailwind scale classes
  (`p-3`, `text-sm`) are trusted; only arbitrary values are measured.
- Contrast is checked only for hex colors declared in the same rule.
  `rgb()`, `hsl()`, named colors, inherited backgrounds, and images
  are not evaluated, alpha in 8-digit hex is ignored, and the 4.5:1
  floor is applied to large headings too (WCAG allows 3:1 there).
- Interaction states are detected per file, not per element: one
  focus style anywhere silences `state-focus-missing` for the file.
- Text in comments and strings can trigger the substring-based rules
  (for example `transition: all` inside a comment).
- A font size under 12px may be a deliberate caption or label, and a
  page whose buttons are never disabled will still be told a disabled
  state is missing. Treat findings as review prompts, not verdicts.
- Motion durations are not measured; the 120–240ms guidance lives in
  the skill workflow.
- One or two off-grid spacing values are tolerated (optical
  exceptions exist); the rule fires at three.

## Provenance

kerfwell was written from scratch. Public design skills were studied
for ideas and rewritten in original words; no third-party code or
text is included.

| Studied source | Its license | Idea taken |
|---|---|---|
| premium-ui-revamp-skill (buildfastwithai/buildfast-skills) | MIT | Audit a built UI, then revamp inside the existing stack while preserving behavior |
| design-taste-frontend (Leonxlnx/taste-skill) | MIT | Anti-slop direction; one design system; verify the rendered result |
| impeccable polish (pbakaus/impeccable) | Apache-2.0 | Polish as a final pre-shipping pass, separate from critique |
| emil-design-eng (emilkowalski/skills) | MIT | Motion decisions: whether to animate, easing, speed, small invisible details |

## License

MIT — see [LICENSE](LICENSE). You may use, copy, modify, and
distribute this software, including commercially, provided the
copyright and permission notices are kept.


## More open-source projects by ViBAAN

- [HostCode](https://github.com/xvibaan/hostcode) — native Rust code editor, no Electron, zero telemetry
- [HostNavik](https://github.com/xvibaan/hostnavik) — Rust headless AI browser without Chromium
- [apikhoj](https://github.com/xvibaan/apikhoj) — offline Rust CLI to search public APIs
- [sansgloss](https://github.com/xvibaan/sansgloss) — Rust scanner for AI-generated-looking UI
- [RozgarAI](https://github.com/xvibaan/rozgarai) — self-earning agent experiment, paper mode only
- [HOST AI Hinglish Model](https://github.com/xvibaan/host-ai-hinglish-model) — small offline Hinglish LLM experiment

Built in the open as part of HOST AI. Honest status over hype: if a project is staging, paper-mode, or not production-ready, its README says so.
