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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
Cut `specs/web-ui.md` (104 live requirements, 43 KB) into one spec per part of the interface, each within the bounds,
sorted into Behaviour and Contract with its happy paths, the old ids kept as `withdrawn: moved to XYZ-n`. No change of
behaviour and no rewording of a statement beyond retargeting its cross-references; no code change but the `// spec:`
citations and comments.

Proposed cut (`web-ui.md` keeps `WEB` for what spans every page; the others are new):

| spec | id | WEB ids moved | live |
|---|---|---|---|
| `web-ui.md`: server and layout (stays) | WEB | 1, 2, 3, 5, 8, 10–14, 24, 37, 44, 52, 62, 63, 67, 69, 77, 78, 84, 101, 102, 106, 107, 108, 124, 125, 127 | 29 |
| `web-home.md`: home page and maps | WHM | 4, 9, 64–66, 70–76, 116, 117 | 14 |
| `web-items.md`: domain, feature, use case pages (reviews and edits shown, narrative, preview) | WIT | 6, 7, 15–23, 25, 68, 79, 80, 82, 87, 89–92, 100, 118–120, 122, 123 | 27 |
| `web-code.md`: code pages, files page, collected docs | WCD | 26–36, 38, 47–51, 61, 126 | 19 |
| `web-search.md`: search box, search page, glossary | WSR | 39–43, 45, 46, 109–112 | 11 |
| `web-rules.md`: rules page | WRL | 53–56 | 4 |

## Plan
1. [x] Move the item pages to `specs/web-items.md` (WIT): requirements numbered in their new order under Behaviour
   then Contract, their scenarios and non-goals with them, WEB stubs `withdrawn: moved to WIT-n`, the `// spec:` of the
   tests and the WEB ids of other specs, comments and docs retargeted, 1–3 happy paths cited by the tests that drive
   them; verified by `cardinal run project-check` (check-specs: WIT accepted, no unknown id); makes true the split of
   the item pages. (autonomous)
2. [x] Same move for the home page and maps (`specs/web-home.md`, WHM); verified by `cardinal run project-check`.
   (autonomous)
3. [x] Same move for the code, files and collected docs pages (`specs/web-code.md`, WCD); verified by
   `cardinal run project-check`. (autonomous)
4. [x] Same move for the search and the glossary (`specs/web-search.md`, WSR) and the rules page
   (`specs/web-rules.md`, WRL); verified by `cardinal run project-check`. (autonomous)
5. [x] Sort what stays in `specs/web-ui.md` into Behaviour and Contract (ids unchanged), its Intent to the server and
   layout, 1–3 happy paths cited by their tests; verified by `cardinal run project-check` (no warning left on
   `web-ui.md`: bounds, behaviour, happy path). (autonomous)
6. [x] Docs of the whole issue and the fixes of the `high` review; verified by `cardinal run project-check`.
   (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 2e4a4b3c09602dedefd10998178c79e794b0d13e
- Cut: the one of the table (1a).
- The `WEB-n` other specs, code comments and `docs/` cite are retargeted to the new ids (2a).

## Deliverable 1: item pages (`specs/web-items.md`, WIT)

- done: 27 requirements of the pages of a domain, a feature and a use case moved to `specs/web-items.md` (WIT-1 to
  WIT-8 Behaviour, WIT-9 to WIT-27 Contract) with their 24 scenarios and 3 non-goals, the WEB ids left
  `withdrawn: moved to WIT-n`; the `// spec:` of the tests and the ids other specs, comments and docs cite retargeted;
  happy paths WIT-H1 (a new walk test, `tests/item_walk.rs`) and WIT-H2 (`tests/edit_pages.rs`); the docs that name
  the web spec point to the `specs/web-*.md`.

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass |
| specs | pass, `web-items.md` accepted, every requirement and happy path traced |
| docs | `docs/dev/web-ui.md`, `docs/crates/render-mcp-cli.md`, `docs/ARCHITECTURE.md` |
| size | 683 changed lines; no file over 800 lines (the walk test in a file of its own, `item_pages.rs` at 947) |

- red: WIT-H1, WIT-H2: none, both trace behaviour the pages already have (a move, no change of behaviour).
- Code review: no findings.
- not verified: none.
- decisions needed: none.

## Deliverable 2: home page and maps (`specs/web-home.md`, WHM)

- done: 14 requirements of the home page and the maps moved to `specs/web-home.md` (WHM-1 to WHM-8 Behaviour, WHM-9
  to WHM-14 Contract) with their 13 scenarios and 3 non-goals, the WEB ids left `withdrawn: moved to WHM-n`, their
  citations retargeted; happy paths WHM-H1 (the existing test of the order of the home page) and WHM-H2 (a new walk
  test of `tests/map_page.rs`).

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass |
| specs | pass, `web-home.md` accepted, every requirement and happy path traced |
| docs | n/a: the docs name the `specs/web-*.md` since deliverable 1; ids retargeted in `docs/crates/render-mcp-cli.md` |
| size | 269 changed lines; no file over 800 lines |

- red: WHM-H1, WHM-H2: none, both trace behaviour the pages already have.
- Code review: no findings.
- not verified: none.
- decisions needed: none.

## Deliverable 3: code, files and collected docs (`specs/web-code.md`, WCD)

- done: 19 requirements of the code pages, the files page and the collected docs moved to `specs/web-code.md`
  (WCD-1 to WCD-8 Behaviour, WCD-9 to WCD-19 Contract) with their 20 scenarios and 3 non-goals, the WEB ids left
  `withdrawn: moved to WCD-n`, their citations retargeted; happy paths WCD-H1 and WCD-H2 (two new walk tests of
  `tests/code_page.rs`) and WCD-H3 (the existing test of a collected doc rendered).

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass |
| specs | pass, `web-code.md` accepted, every requirement and happy path traced |
| docs | n/a: ids retargeted in `docs/crates/render-mcp-cli.md` |
| size | within the limit; no file over 800 lines |

- red: WCD-H1, WCD-H2, WCD-H3: none, they trace behaviour the pages already have.
- Code review: no findings.
- not verified: none.
- decisions needed: none.

## Deliverable 4: search, glossary and rules (`specs/web-search.md`, WSR; `specs/web-rules.md`, WRL)

- done: 11 requirements of the search and the glossary moved to `specs/web-search.md` (WSR-1 to WSR-6 Behaviour,
  WSR-7 to WSR-11 Contract) and 4 of the rules page to `specs/web-rules.md` (WRL-1 to WRL-3 Behaviour, WRL-4
  Contract), with their 16 scenarios and 4 non-goals, the WEB ids left `withdrawn: moved to ...`, their citations
  retargeted; happy paths WSR-H1, WSR-H2 and WRL-H1 cited by the existing tests that drive those flows.

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass |
| specs | pass, `web-search.md` and `web-rules.md` accepted, every requirement and happy path traced |
| docs | n/a: no doc names these ids |
| size | 288 changed lines; no file over 800 lines |

- red: WSR-H1, WSR-H2, WRL-H1: none, cited by existing tests of behaviour the pages already have.
- Code review: no findings.
- not verified: none.
- decisions needed: none.

## Deliverable 5: what stays in `specs/web-ui.md` sorted

- done: the 29 requirements left in `specs/web-ui.md` sorted into Behaviour (12) and Contract (17), ids unchanged,
  the withdrawn ones after them; the Intent says the spec holds what every page shares; WEB-106 cites SFM-15 for the
  withdrawn WEB-105; happy paths WEB-H1 (a new test through the binary, `crates/retrodoc-cli/tests/ui.rs`) and
  WEB-H2 (the existing test of the French pages).

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass |
| specs | pass, no warning left on `web-ui.md` (20 KB, 29 live requirements, Behaviour, happy paths) |
| docs | n/a for this deliverable: the docs of the whole issue follow |
| size | 162 changed lines; no file over 800 lines |

- red: WEB-H1, WEB-H2: none, they trace behaviour the interface already has.
- Code review: no findings.
- not verified: none.
- decisions needed: none.

## Deliverable 6: docs of the whole issue and fixes of the `high` review

- done: `skill:update-docs` over the base: the docs already name the `specs/web-*.md`, and no code, doc or spec
  cites a moved WEB id any more (ADR 0057 and the closed issues keep theirs, as history). Fixes of the `high`
  review: WSR-8 cites WSR-2, WSR-3 and WSR-7 (the renumbered range `WSR-2 to WSR-7` took in the panel and the
  glossary); the test of WEB-H1 opens the printed URL and reads the tree itself; `href_of` of the walk tests stops at
  the closing quote; `docs/ARCHITECTURE.md` no longer describes the dropped actors matrix (pre-existing, on a line
  this issue rewrote).

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass |
| specs | pass |
| docs | `docs/ARCHITECTURE.md` |
| size | within the limit; no file over 800 lines |

- red: none (fixes of wording and of tests).
- Code review (`low`, this deliverable): no findings.
- Code review (`high`, whole issue): 4 findings: the WSR-8 range fixed; the WEB-H1 test fixed; `href_of` fixed,
  left copied in `tests/item_walk.rs` and `tests/code_page.rs` (two test binaries, a shared module for six lines
  would cost more than it saves); the matrix of `docs/ARCHITECTURE.md` fixed.
- not verified: none.
- decisions needed: none.
