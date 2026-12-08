---
priority: high
why: 'the review form fills the first screen of every section page: the reader must scroll past a form before reading what the section does'
---
# Put the review of a section beside its content, not above it

# Goal
On the page of a domain, a feature or a use case, the review form (status, comment, "Correct the text", save,
"Settle with the agent") comes right under the heading, above the description, the use cases and the narrative.
The page reads as a form first and as docs second, and the "Review" button above the form points to the form right
below it. Keep under the heading a compact bar (the status of the review, "Review", "Settle"), and open the form in a
panel beside the content (a drawer on a narrow window), so that the content of the section is the first thing the
page shows.

# Findings
* 2026-12-08, `retrodoc ui --ask` at 97bd7d0a on a linkding run, shots `design-review-97bd7d0a` of `just screenshots`
  (in the runs directory): on the feature and use case pages at 1440 px, the review panel takes from about 280 px to
  700 px, the description sits above it in one line, the use cases start at about 740 px.
* At 500 px (domain page), the tree of the domains then the review form fill the first screen: no line of the
  content of the section is visible without scrolling.
* The primary "Review" button (SFM-6) links to `#review`, the form that starts under it.

# Approach
1. A compact review bar under the heading: the status badge, its outdated mark, "Review" (opens the panel), "Settle
   with the agent" when served with `--ask`.
2. The form of SFM-1 moved into a side panel (a `<dialog>` or an `aside` toggled by `:target`, so that it works
   without script and `#review` keeps opening it), a drawer at the bottom or the right on a narrow window.
3. Or the form moved after the content, the bar linking to it (the least change, but the reviewer loses the text
   while writing the comment).
Shoot `just screenshots` before and after.

# Specs
* `specs/section-form.md`: SFM-1, SFM-6 (where the form and its entry sit), SFM-H1.
* `specs/web-items.md`: WIT-1, WIT-2, WIT-3 (the order of the page), WIT-6.

# Milestone
A web interface that reads first and reviews fast

# Resources
* `crates/retrodoc-web/templates/section_form.html`, `domain.html`, `feature.html`, `use_case.html`, `macros.html`
  (`section_actions`).
* `crates/retrodoc-web/assets/style.css`, `docs/dev/web-ui.md` (components "section actions", `section.review`).

# Hints
* Tests find forms by their exact markup (`docs/dev/web-ui.md`): add a class after the existing attributes.
* The settle flow (`specs/section-settle.md`) fills this form from the ask page: the link "Fill the form" must still
  land on an open form.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-08

## Understanding
The form of a section moves after the whole content of its page, in a panel `aside#review` shown only while the
address targets `#review` (beside the content when wide, over it when narrow), a close link in it; under the heading,
a bar: the status badge (or "not reviewed"), its outdated mark and "Review". Out of scope: the debt page (DRV).

## Plan
1. [x] Review bar and panel: the bar under the heading of the three section pages, the form moved to the end of the
   content in `aside#review` with its close link, the `:target` panel styles (wide and narrow), a save answering
   `?saved=1#review`; verified by page tests of the order of the page, the bar, the panel, the redirect, and
   `just screenshots` before and after; makes true SFM-6, SFM-9, SFM-19, WIT-6 (about 400 lines). (autonomous)
2. [x] Fixes of the `high` review of the issue: the content narrowed beside the panel only from 72rem (it was
   crushed between 48rem and 72rem), the error of an unreadable `reviews.json` in the bar (WIT-19), the close link
   back to the bar (`#review-bar`) rather than the top, the panel focused when opened (`tabindex="-1"`); verified by
   `tests/review_panel.rs` and a shot at 1000 px. (autonomous)

## Decisions
- Mode: autonomous
- Answers (user, 2026-12-08): 1 a (`:target` panel), 2 a (`specs/debt-review.md`), 3 a (no keys), 4 a (close each issue once done)
- Base commit: 2d5d8059e09e53d0934a731100383188ceed70bd
- Queue: web_ui_review_panel_beside_the_content, web_debt_rows_one_layout, web_debt_triage_in_place
- Rests on: SFM-6, SFM-8, SFM-9, SFM-15, SFM-19, WIT-1, WIT-2, WIT-3, WIT-6; `templates/section_form.html`,
  `domain.html`, `feature.html`, `use_case.html`, `macros.html`, `src/section_form.rs`, `assets/style.css`,
  `docs/dev/web-ui.md`.
- File size: `src/texts.rs` (1,452) and `tests/item_pages.rs` (947) are over the limit: the new labels go in
  `src/texts/review.rs`, the tests in a new `tests/review_panel.rs`.

## Summary of deliverable 1
- done: under the heading, `review_bar.html` (Review, the status badge or "Not reviewed", the outdated badge); the
  form at the end of the content in `aside.review-panel#review`, shown by `:target` (fixed at the right, the content
  narrowed by `main:has()`, full width under 48rem), a close link; a save redirects to `?saved=1#review`; the
  refused fragment is the whole panel (`hx-target="#review"`); `stills.mjs` opens the panel to clip it.
- checks: tests (`tests/review_panel.rs` new, `section_form.rs`, `form_states.rs` updated) green; lint clean;
  specs SFM and WIT accepted; docs `docs/dev/web-ui.md`, `docs/crates/render-mcp-cli.md`, `docs/review-walkthrough.md`.
- red: SFM-19, SFM-6, WIT-6: no `aside.review-panel` in the page; the bar held no badge of the review.
- screenshots: `after-review-panel` beside `design-review-97bd7d0a`; the panel open checked by hand at 1440 and 500 px.
- not verified: the GIFs and stills of `docs/review-walkthrough.md` are not shot again (they need a paid settle run).
## Summary of deliverable 2
- done: the four findings of the `high` review fixed; `docs/dev/web-ui.md` updated.
- red: WIT-19, SFM-19: the bar held no error badge; the panel had no `tabindex` and closed to `#`.
- Code review: low on the fixes, see the commit.

