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
