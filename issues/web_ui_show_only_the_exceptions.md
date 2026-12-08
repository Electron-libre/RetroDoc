---
priority: low
why: 'a comfort of reading: repeated marks and long lines, no task blocked'
---
# Show the scores that need attention only, on one legend, in lines of a readable length

# Goal
The lists of use cases repeat "100% all steps supported by the cited code" on each row, though only a lower score
tells the reader something. The confidence badges change colour without a legend (40 % in gold, 70 % in grey). The
prose runs across the whole width of the content, about 130 characters per line at 1440 px. Show a score only when
it falls under its threshold, give the badges one scale with a legend, and bound the width of the prose.

# Findings
* 2026-12-08, linkding run at 97bd7d0a, shot `feature-1440` of `design-review-97bd7d0a`: 11 of the 12 use cases of
  "Bookmark CRUD Operations" carry "100% all steps supported by the cited code"; the 12th (88 %) carries its reason.
* The rules show "40%" in a gold badge and "70%" in a grey one, with no legend on the page.
* The description and narrative lines of the use case page run to about 130 characters at 1440 px.

# Approach
1. In the lists, the score and its reason shown only below a threshold (the one of WIT-9 or its own); the full
   score stays on the page of the item.
2. Three levels of confidence (low, medium, high) with one colour each, named in a legend reached from the badge.
3. `max-width` around 75ch on the prose (description, narrative, lists), the tables and diagrams keeping the full
   width.

# Specs
* `specs/web-items.md`: WIT-9, WIT-11 (every score shown with its reason: amend for the lists).

# Milestone
A web interface that reads first and reviews fast

# Resources
* `crates/retrodoc-web/templates/feature.html`, `domain.html`, `macros.html`, `assets/style.css`.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-08

## Understanding
A score shows in the lists only when under 100 %, the badges take three levels with a legend, the prose
is bounded to 75 characters. Out of scope: the scores of the pages of the items, kept in full.

## Plan
1. [x] The lists of features and use cases show a score only under 100 %; verified by page tests; makes true WIT-29
   (about 200 lines). (autonomous)
2. [x] Three levels of confidence with a legend; verified by page tests; makes true WIT-30 (about 250 lines). (autonomous)
3. [x] The prose bounded to 75ch; verified by a stylesheet test and screenshots; makes true WEB-131 (about 60
   lines). (autonomous)

## Decisions
- Mode: autonomous
- Answers (user, 2026-12-08): 1 a (high from 80 %), 2 a (`<details>` opened by a few lines of script on a wide window, folded without script), 3 a (no "Show all"), 4 a (a score in the lists under 100 %)
- Base commit: 630953cc505448b4f3ba0ae4e13a2c5b6c458fd8
- Queue: web_ui_contrast_of_the_controls, web_ui_compact_business_rules, web_ui_show_only_the_exceptions, web_ui_navigation_and_mobile_tree
- Deliverables 1 to 3 done in one commit: they share the confidence badge, its macro and its tests.
- The classes of the levels are `conf-low`, `conf-medium`, `conf-high`: `level-n` already names the cells of the
  heatmap, whose background a first try took.
- The legend sits in the footer of every page, the level of a badge in its `title`.

## Summary (deliverables 1 to 3)
done: the lists show a score only under 100 %, a badge shows its level with a legend at the foot of the page, the
prose is at most 75ch wide.

| check | result |
|---|---|
| tests | `tests/score_exceptions.rs` new; `audit_page`, `search_page`, `item_pages` updated for the classes of the levels |
| lint | clippy pedantic clean |
| specs | WIT-29, WIT-30, WEB-131 traced; `specs/web-items.md` accepted; `specs/web-ui.md` draft until WEB-128, WEB-129 |
| docs | `docs/dev/web-ui.md` (badge, prose) |
| screenshot | linkding "Bookmark CRUD Operations" at 1440: 11 of 12 use cases without score, the line under 75ch |

red: WIT-29, WIT-30: every row showed its score and no badge named a level.

Issue done.
