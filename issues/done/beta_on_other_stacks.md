---
priority: high
why: 'a beta open to a wide public will meet stacks RetroDoc never ran on; what it supports must be measured before it is announced'
---
# Measure a generate on applications outside Ruby and Python

# Goal
Every real run so far was on Ruby or Python applications (the benchmark apps, the default smoke repository, a large
Rails application). A public beta will be tried on any stack. Expected: one `generate` on three public applications
of other stacks, what breaks or degrades written as dated findings, the issues they call for, and the list of stacks
the beta announces as supported, tried or unsupported.

# Findings
* 2026-11-30: tree-sitter parses 15 languages (`crates/retrodoc-ingest`, `tree_sitter_reference_languages` done),
  but the resolved references (`crates/retrodoc-ingest/src/resolve/`) exist for Ruby and Python only.
* 2026-11-30: the ledger holds no run on an application whose main language is not Ruby or Python.
* 2026-11-30: a benchmark run of linkding on `deepseek-chat` is about $0.2 to $0.4 (ledger, 2026-11-03), so three
  runs of applications of a similar size cost a few dollars.

# Approach
1. Pick with the user three public applications of a size close to linkding, of three stacks a wide public uses
   (candidates: TypeScript/Node, Java or Kotlin with Spring, Go or PHP), each with business features.
2. Per application: `generate --estimate`, the user's go, one `generate` on `deepseek-chat`, then `report` and a
   reading in `retrodoc ui`; note the warnings, the entry points found against the routes of the app, the domains,
   the empty or technical use cases, the calls and tokens per pass and the duration.
3. Write the findings in `docs/findings.md`, one issue per defect worth fixing before the beta, and the support
   statement the README of the beta will carry.

# Milestone
A public beta

# Resources
* `specs/language-agnostic.md`, `specs/resolved-references.md`, `docs/crates/core-ingest.md`.
* Skills `smoke-test`, `quality-benchmark`; the measures ledger.

# Hints
* Paid runs: estimate first and ask before each; record each in the ledger.
* Public applications only, so they may be named in the findings.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
Measure one `generate` (deepseek-chat) on three public applications of stacks other than Ruby and Python, write what
breaks or degrades as dated findings (`docs/findings.md`, section 17), one issue per defect worth fixing before the
beta, and the support statement the beta README will take. No fix of RetroDoc here: the defects become issues.

## Plan
1. [x] Application 1, linkwarden (TypeScript, Next.js): clone at a pinned commit, `generate --estimate`, the user's go, one
   `generate`, `report`, a reading in `retrodoc ui`; findings in `docs/findings.md` §17; verified by the ledger line and
   the findings (warnings, entry points against the routes, domains, empty or technical use cases, calls and tokens per
   pass, duration); makes true the Goal for this stack. (autonomous)
2. [x] Application 2, spring-petclinic-rest (Java, Spring Boot): same steps, findings appended to §17. (autonomous)
3. [x] Application 3, Miniflux (Go): same steps, findings appended to §17. (autonomous)
4. [x] Synthesis: the support statement (supported / tried / unsupported per stack of the reference set of
   `specs/language-agnostic.md`) at the end of §17, one issue per defect worth fixing before the beta
   (`skill:create-issue`, milestone "A public beta"), the ledger's planned measures updated; verified by
   `cardinal run check-issues` and `just check`. (autonomous)
5. [x] Fixes of the `high` review of the whole issue: the estimate figures, Go (Gin), C and C++, the counts of §17;
   verified by the `low` review and `just check`. (autonomous)

## Decisions
- Mode: autonomous (the paid runs still wait for the user's go after each estimate)
- Base commit: e1381bc3f0b88041d757c7e5d4128fe93cade17d
- Applications (answers 1 a, 2 a, 3 a): linkwarden/linkwarden (TypeScript, Next.js), spring-petclinic/spring-petclinic-rest (Java, Spring Boot), miniflux/v2 (Go).

## Deliverable 1 summary
- done: the three paid runs (linkwarden, spring-petclinic-rest, Miniflux; ~$1.17 in all, ledger lines of 2026-11-30)
  and `docs/findings.md` §17 opened with the table of the three runs and the linkwarden findings.
- red: none (a measure, no test).
- Code review: no findings
- not verified: the rerun of `generate` (its estimate gave 0 calls; the run itself was refused by the permission
  classifier); the reading in `retrodoc ui` was a crawl of every page plus a sample of pages, not a full reading.
- decisions needed: none.

## Deliverable 2 summary
- done: the findings of spring-petclinic-rest in `docs/findings.md` §17 (run made with the others, see deliverable 1).
- red: none (a measure, no test).
- Code review: no findings
- not verified: as in deliverable 1 (rerun estimated only, the reading a crawl and a sample).
- decisions needed: none.

## Deliverable 3 summary
- done: the findings of Miniflux in `docs/findings.md` §17 (run made with the others, see deliverable 1).
- red: none (a measure, no test).
- Code review: no findings
- not verified: as in deliverable 1.
- decisions needed: none.

## Deliverable 4 summary
- done: the support statement and the figures for the beta README at the end of `docs/findings.md` §17; issues
  `readme_of_any_case` (high), `uncategorized_domain_in_the_web_ui` (medium), `business_resource_left_uncategorized`
  (medium), all in the milestone "A public beta"; the ledger's planned measures (G11).
- red: none (a measure, no test).
- Code review: no findings
- not verified: none beyond deliverable 1.
- decisions needed: none. Follow-ups for other issues (not edited here): `token_cap` may use the low entry points
  estimate on Go and TypeScript; `default_model_for_the_beta` meets the two DeepSeek refusal warnings on every run.

## Deliverable 5 summary
- done: the 7 findings of the `high` review (`Code review high: 7 findings`) fixed in `docs/findings.md` §17: the
  estimate missed linkwarden's tokens out and several passes besides the entry points; Go (Gin) added to the tried
  stacks; C and C++ given their own row; 95 to 700 source files; the `uncategorized` bucket counted in the domains;
  the set-apart use cases of petclinic's technical domain.
- red: none (docs only).
- Code review: no findings
- not verified: none.
- decisions needed: none.
