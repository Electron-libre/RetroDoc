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
