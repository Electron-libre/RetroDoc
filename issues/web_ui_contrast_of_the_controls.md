---
priority: medium
why: 'the fields fail the WCAG 2.1 AA contrast of controls; the fix is small'
---
# Make the edges of the fields visible and the smallest text readable

# Goal
The border of the fields (`--border`, `#2a2a31`) has a contrast of 1.35:1 on the background and 1.25:1 on the
surface, under the 3:1 that WCAG 2.1 AA (1.4.11) asks of the edge of a control: the comment box, the selects and
the search box are barely visible. The hint of the statuses and the badges are about 11 px. Raise the contrast of the
edges of the controls to 3:1 at least and no text under 12 px.

# Findings
* 2026-12-08, contrasts computed from `:root` of `crates/retrodoc-web/assets/style.css` at 97bd7d0a: `--border` on
  `--bg` 1.35:1, on `--surface` 1.25:1; `--text-muted` on `--bg` 6.62:1, on `--surface-2` 5.63:1 (pass); the text of
  the gold button 9.17:1 (pass); `--gold-dark` underline 4.27:1 (pass).
* Shots of `design-review-97bd7d0a`: the comment box of the review panel and the domain select of the debt page
  barely stand out from their panel.

# Approach
1. A `--border-control` variable of at least 3:1 on `--bg` and `--surface` (around `#5a5a64`), used by `input`,
   `select`, `textarea` and the chips; `--border` kept for the frames of panels and cards, which are not controls.
2. The hint and badge sizes raised to `--text-xs` (12 px) at least.
3. A check of the contrasts of the design variables in a test or a script, so that a change of the charter keeps
   them.

# Milestone
A web interface that reads first and reviews fast

# Resources
* `crates/retrodoc-web/assets/style.css`, `assets/diagrams.js` (copies the colours), `docs/dev/web-ui.md` (design
  variables).

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-08

## Understanding
The edges of the controls reach 3:1 and no text is under 12 px; a test reads the design variables of
`style.css` and checks the contrasts, so that a change of the charter keeps them. Out of scope: the colours of the
diagrams.

## Plan
1. [x] `--border-control` on inputs, selects, textareas and chips, small texts at `--text-xs` at least, a test
   computing the contrasts from `:root`; verified by `tests/contrast.rs` and a screenshot; makes true WEB-130 (about
   200 lines). (autonomous)

## Decisions
- Mode: autonomous
- Answers (user, 2026-12-08): 1 a (high from 80 %), 2 a (`<details>` opened by a few lines of script on a wide window, folded without script), 3 a (no "Show all"), 4 a (a score in the lists under 100 %)
- Base commit: 630953cc505448b4f3ba0ae4e13a2c5b6c458fd8
- Queue: web_ui_contrast_of_the_controls, web_ui_compact_business_rules, web_ui_show_only_the_exceptions, web_ui_navigation_and_mobile_tree
- `--border-control` is `#6b6b75`: 3.66:1 on `--bg`, 3.39:1 on `--surface`, 3.11:1 on `--surface-2` (the
  background of the fields); hover lifts the edge to `--text`. The only texts under 12 px were the 10 and 11 px
  labels of the trend charts.

## Summary (deliverable 1)
done: the edges of the controls at 3:1 and more, no text under 12 px, both checked by a test reading `style.css`.

| check | result |
|---|---|
| tests | `tests/contrast.rs` green |
| specs | WEB-130 traced; `specs/web-ui.md` stays draft until WEB-128, WEB-129, WEB-131 |
| docs | `docs/dev/web-ui.md` (design variables) |
| screenshot | debt page with the review panel, 1440 wide: fields and chips framed |

red: WEB-130: no `--border-control` in `:root`.

Issue done.
