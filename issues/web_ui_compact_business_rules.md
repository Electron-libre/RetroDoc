---
priority: medium
why: 'the rules make the pages of a feature and a domain several screens long'
---
# Show the business rules of a section as compact rows with their evidence folded

# Goal
On the page of a feature, a domain or a use case, each business rule takes four to five lines: its statement, then
sub-bullets "Entities", "Use cases", "Code" and sometimes "Test". A feature with 17 rules makes a page about 3,600 px
high, a domain over 6,000 px at a narrow window. Show a rule in one row (its kind, its confidence, its statement) with
its evidence folded under it, and group the rules by kind, so that the reader scans them.

# Findings
* 2026-12-08, linkding run at 97bd7d0a, shots of `design-review-97bd7d0a`: the feature "Bookmark CRUD Operations"
  lists 17 rules, from about 1,460 px to 3,450 px of a page about 3,600 px high at 1440 px; the domain "Bookmark
  Management" at 500 px is higher than the 6,000 px the shot holds, its rules taking most of it.
* Each rule repeats its feature or use case link inline on the domain page.

# Approach
1. One row per rule: a kind chip, the confidence badge, the statement; the entities, use cases, code and test in a
   `<details>` under it.
2. Rules grouped under a sub-heading per kind (validation, permission, computation, state transition), with counts.
3. Beyond a number of rules, the list folded after the first ones, with "Show all".

# Specs
* `specs/web-rules.md` and `specs/web-items.md`: the requirements that list the rules of a section (amend their
  shape, keep what they show).

# Milestone
A web interface that reads first and reviews fast

# Resources
* `crates/retrodoc-web/templates/feature.html`, `domain.html`, `use_case.html`, `macros.html`, `src/view.rs`,
  `src/rules.rs`.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-08

## Understanding
The rules of a section read as one row each (confidence, statement), grouped by kind with counts, their
feature or use case, entities and evidence folded. Out of scope: the rules page `/rules` (WRL).

## Plan
1. [x] One row per rule with its evidence in a `<details>`, on the domain, feature and use case pages; verified by
   page tests; makes true WIT-28 for the row (about 300 lines). (autonomous)
2. [x] The rules grouped by kind under sub-headings with counts; verified by page tests and screenshots at 1440 and
   500 px; makes true WIT-28 (about 250 lines). (autonomous)

## Decisions
- Mode: autonomous
- Answers (user, 2026-12-08): 1 a (high from 80 %), 2 a (`<details>` opened by a few lines of script on a wide window, folded without script), 3 a (no "Show all"), 4 a (a score in the lists under 100 %)
- Base commit: 630953cc505448b4f3ba0ae4e13a2c5b6c458fd8
- Queue: web_ui_contrast_of_the_controls, web_ui_compact_business_rules, web_ui_show_only_the_exceptions, web_ui_navigation_and_mobile_tree
- Deliverables 1 and 2 done in one commit: the row and the group are the same macro and the same tests.
- The kinds are five, `limit` included: WIT-28 orders them as `RuleKind` declares them.

## Summary (deliverables 1 and 2)
done: the rules of a domain, a feature and a use case as rows (confidence, statement) under one sub-heading per
kind with its count, their evidence folded.

| check | result |
|---|---|
| tests | `tests/rule_rows.rs` new, `tests/item_pages.rs` reordered (the kind before the statement) |
| lint | clippy pedantic clean |
| specs | WIT-28 traced; `specs/web-items.md` stays draft until WIT-29, WIT-30 |
| docs | `docs/dev/web-ui.md` (rule rows) |
| screenshot | linkding "Bookmark CRUD Operations" at 1440: 17 rules in about 750 px, 2,000 before |

red: WIT-28: no `<h3 class="rule-kind">` on the page.

Issue done.
