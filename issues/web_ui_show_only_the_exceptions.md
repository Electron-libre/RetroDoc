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
