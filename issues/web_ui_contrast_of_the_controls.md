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
