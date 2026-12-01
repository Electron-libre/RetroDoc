---
priority: low
why: 'the spec still traces its tests and check-specs passes; the split only makes it readable for the next change of the web interface'
---
# Split the spec of the web interface by page

# Goal
`specs/web-ui.md` outgrows the bounds of a spec and predates the `### Behaviour` / `### Contract` subsections and the
happy paths: a reader can't tell what the user gets before the formats and limits. Expected: one spec per
sub-capability of the interface (for instance server and layout, item pages, code and files, search and glossary,
rules), each within the bounds, with its Behaviour, Contract and happy paths, and the moved requirements still
resolving from their old ids.

# Findings
* 2026-11-30, `cardinal run check-specs` at `f4f731ef`: `specs/web-ui.md` holds 102 live requirements over the 40 of
  `spec_max_requirements` and about 40 KB over the 25 KB of `spec_max_bytes`; it has no `### Behaviour` and no happy
  path. `specs/web-actors.md` already took the actors page out of it (WEB-57 to WEB-60 withdrawn).
* Left out of `issues/done/uncategorized_domain_in_the_web_ui.md`, which only added WEB-125 (decision recorded there).

# Approach
1. Group the requirements by the page or concern they describe; propose the cut (spec names, ids moved) for
   validation before moving anything.
2. Move each group to its spec (`skill:write-spec`: a moved requirement takes the next number of its new spec, its
   old one stays `withdrawn: moved to XYZ-n`), then retarget the `// spec:` of the tests.
3. Sort each new spec into Behaviour and Contract and open its Scenarios with its happy paths.

# Specs
* `specs/web-ui.md` and the new specs the cut creates.

# Milestone
A public beta

# Resources
* `specs/README.md` (format, bounds, moves), `specs/web-actors.md` (an earlier move), `.claude/skills/write-spec`.

# Hints
* A move that also edits counts twice in `cardinal run deliverable-size`: move first, then reword, in separate
  deliverables.
