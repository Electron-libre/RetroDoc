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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-08

## Understanding
Every debt row gets one layout (kind badge, what and name, feature and domain, priority as a value and gauge with its
parts folded, one action: Review, Open or none, then its score or reason on its own line); the kind filter offers only
the kinds the run has, each with its count. Out of scope: reviewing in place (DRV).

## Plan
0. [x] Move the run of the debt tests (`generated_repo`, `uncovered_docs`, the router helpers) from
   `tests/debt_page.rs` to `tests/debt_run/mod.rs`, no change, so that `tests/debt_rows.rs` and the tests of
   `web_debt_triage_in_place` share it; verified by the debt tests unchanged and green. (autonomous)
1. [x] One row layout: the row template, "Open" for an item with a page and no form, the priority gauge with its
   parts in `details`, the styles; verified by debt page tests of the order of a row and its action; makes true
   DBT-27, DBT-40 (about 350 lines). (autonomous)
2. [x] The kinds the run has: the kind filter built from the items of the run with their counts, plus the kind
   asked; verified by a debt page test; makes true DBT-10 (about 150 lines). (autonomous)
3. [x] Fixes of the `high` review: the Open link named by its item, the meter hidden from screen readers;
   verified by `tests/debt_rows.rs`. (autonomous)

## Decisions
- Mode: autonomous
- Answers (user, 2026-12-08): 1 a (`:target` panel), 2 a (`specs/debt-review.md`), 3 a (no keys), 4 a (close each issue once done)
- Base commit: 2d5d8059e09e53d0934a731100383188ceed70bd
- Queue: web_ui_review_panel_beside_the_content, web_debt_rows_one_layout, web_debt_triage_in_place
- Rests on: DBT-1, DBT-10, DBT-27, DBT-40, SFM-7, WEB-107, WEB-108; `templates/debt_list.html`, `templates/macros.html`,
  `src/debt.rs`, `src/view.rs` (`Filter`), `src/texts.rs`, `assets/style.css`.
- File size: `src/texts.rs`, `src/view.rs` and `tests/debt_page.rs` are over the limit: the counts of the kinds are
  built in `src/debt.rs` (no change to `Filter`), the new label in a new `src/texts/debt.rs`, the tests in a new
  `tests/debt_rows.rs`.
- Stale plan check (after `web_ui_review_panel_beside_the_content`): it changed `assets/style.css` and the
  section templates; no impact on the rows of the debt.
- Added deliverable 0, a move with no change: the tests of the rows need the run with an undocumented rule that
  only `tests/debt_page.rs` built, and that file is over the size limit.

## Summary of deliverable 1
- done: `debt_list.html` rows as `div.row-head` (kind, section, feature, domain, `details.priority` with a gold
  `<meter>` against the highest priority of the run and the parts folded, one action: Review or "Open") then
  `div.why-line`; `debt::PriorityView`; the parts-only `priority` text and `texts/debt.rs` (`Priority`, `Open`).
- checks: `tests/debt_rows.rs` new, the priority test of `debt_page.rs` updated, all green; lint clean; docs
  `docs/dev/web-ui.md`, `docs/crates/render-mcp-cli.md`; shots at 1440 and 500 px checked.
- red: DBT-40, DBT-27: no `details.priority` in a row; a rule offered no action.

## Summary of deliverable 2
- done: `debt::filters` offers the kinds the items of the run have, labelled with their count, and the kind asked
  even with no item; `specs/debt-view.md` accepted.
- checks: the DBT-10 test of `debt_page.rs` rewritten, all green; lint clean; docs updated.
- red: DBT-10: the form offered "Low confidence" without its count, and the kinds the run lacks.
- `high` review of the issue: the Open link named by its item (`aria-label`) and the meter hidden from screen
  readers (the summary says its value), fixed in a last deliverable; the counts of the kinds stay those of the run
  (DBT-10): the form is not swapped when the domain changes (`hx-target="#debt-list"`), so counts per domain would
  go stale.

