---
priority: medium
why: 'the debt list is hard to scan: rows of two layouts and the internal formula on each line'
---
# Give every row of the debt list one layout and hide the formula of its priority

# Goal
The rows of the debt page do not look alike: the items of a section carry a "Review" button, those of a rule do not,
so a rule row runs into the next one. Each row shows the formula of its priority ("Priority 3.11: weight 1.00,
weakness 0.88, 2 commits, 1 entry point"), which the reader does not need to choose what to review. The kind
filter offers 16 chips on two lines. Give every row the same layout (kind, title, feature and domain, a gauge of the
priority, one action), keep the formula one hover or one fold away, and shorten the filter.

# Findings
* 2026-12-08, linkding run at 97bd7d0a, shot `debt-1440` of `design-review-97bd7d0a`: 93 items; the rule rows
  ("Undocumented … rule …") have no "Review" button and no gap before the next row; the kind filter shows 16 chips
  (All and 15 kinds) on two lines at 1440 px.
* Each row shows the full line of DBT-27.

# Approach
1. One row template: the kind badge, the kind of section, the title link, feature and domain muted, the priority as
   a small bar with its value, the action at the right (Review, or Open for an item no form covers).
2. The weight, weakness, commits and entry points in a `<details>` or a `title`, so that DBT-27 still holds.
3. The kinds grouped (what the run doubts, what a human marked, what the docs miss, what the code leaves out), or the
   rare kinds under "More"; only the kinds present in the run shown.
4. Possibly a table at a wide window.

# Specs
* `specs/debt-view.md`: DBT-1, DBT-10, DBT-27 (where the figures show).
* `specs/web-ui.md`: WEB-107 (the kinds of the filter).

# Milestone
A web interface that reads first and reviews fast

# Resources
* `crates/retrodoc-web/templates/debt_list.html`, `src/debt.rs`, `assets/style.css`, `docs/dev/web-ui.md` (filter).
