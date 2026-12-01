---
priority: medium
why: 'a broken link on every page that cites a feature of the bucket is the first thing a tester clicking around meets; the Markdown and the web interface also disagree on what is documented'
---
# Show the uncategorized bucket the same way in the docs and the web interface

# Goal
The domain that gathers what no domain claimed (`uncategorized`) is left out of the Markdown docs, but the web
interface shows its features and use cases from the rules, actors, glossary, debt and code pages, and links them to
`/domains/uncategorized`, which answers 404. Expected: one rule for both readers, either the bucket left out of the
web interface too (no link to it, its items not listed), or a page for it in both, marked as unplaced.

# Findings
* 2026-11-30, linkwarden (`24adcc14`) and Miniflux (`a5ff7e74`), deepseek-chat (`docs/findings.md` §17): a crawl of
  every page of `retrodoc ui` gave one error on each, `404 /domains/uncategorized`, linked from the feature pages
  under it; on Miniflux about 30 pages (`/debt`, `/rules`, `/glossary`, `/actors/...`, `/code/...`) link into the
  bucket. spring-petclinic-rest, with no bucket, had no error on its 160 pages.
* `specs/featureless-domains.md`: "The "uncategorized" bucket: it is already left out of the docs."

# Approach
1. Reproduce on the saved Miniflux run (no LLM call): the crawl of the web interface.
2. Decide which reader is right (the Markdown leaves the bucket out on purpose); likely: leave its items out of the
   read model of the web interface as the render does, else give the bucket a page in both.
3. A test of the web interface that no page links to a 404.

# Specs
* `specs/web-ui.md` (a requirement on the bucket), and `specs/featureless-domains.md` if the rule of the docs moves.

# Milestone
A public beta

# Resources
* `crates/retrodoc-web`, `crates/retrodoc-docs` (the read model), `crates/retrodoc-render` (how the bucket is left
  out), `docs/findings.md` §17.
* The saved runs `beta_on_other_stacks-e1381bc-miniflux` and `-linkwarden` of the runs directory.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
The Markdown leaves the `uncategorized` bucket out on purpose (its features are generated but never documented:
`placement.rs`, LOR, EDM); the read model keeps them, so the web pages list and link them. Leave the bucket's
features, use cases and rules out of the read model at load, so every reader (web, MCP, ask, report) agrees with the
Markdown; its code stays on the debt page as code no domain holds. Out of scope: giving the bucket a page.

## Plan
1. [x] Bucket left out of the read model: `GeneratedDocs::load_with_edits` drops the features of `uncategorized`,
   their use cases and rules; verified by a web test that crawls every page of a run with a bucket and meets no 404
   nor any bucket item, and a replay of the crawl on the saved Miniflux run; makes true WEB-125. (autonomous)
2. [x] Review fixes of the `high` review of the issue: test, spec wording, history non-goal, follow-up issue. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: f4f731ef8dc68258ebcaed6886f93157f1a64fc1
- Rule: the bucket is left out of the web interface too (1 a).
- The split of `specs/web-ui.md` (over its bounds, no Behaviour section) goes to an issue of its own (2 a):
  `issues/done/split_the_web_ui_spec.md`.

## Summary of deliverable 1
- done: `GeneratedDocs::load_with_edits` drops the features of `uncategorized`, their use cases and rules; the
  bucket's files stay on the debt page as code no domain holds.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes; new `crates/retrodoc-web/tests/uncategorized.rs` crawls every page |
| lint | clippy pedantic clean |
| specs | WEB-125 traced, `specs/web-ui.md` back to `accepted` |
| docs | README (known limitation reworded), `docs/crates/docs.md`, doc comment of `load` |
| replay | crawl of `retrodoc ui` on the saved Miniflux (2827 pages) and linkwarden (2877 pages) runs: no 404 (one each before) |

- red: WEB-125: `/actors shows \`Night reader\`` (the actor of the bucket's use case)
- not verified: the snapshots of the run history saved before this change still hold the bucket's features: the
  history page shows them removed once, at the next run.
- Code review: no findings
- decisions needed: none

## Summary of the high review of the issue
- done: crawl test asserts it reached the rules, actors, glossary, debt and files pages; WEB-125 scoped to the pages
  of the last run and to links to the bucket; a non-goal states the one-time "removed" of the bucket in the history;
  README no longer claims the coverage report leaves the bucket out.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| specs | WEB-125 reworded, non-goal added, `accepted` |

- red: none (the review fixes tighten an existing test)
- Code review: 4 findings
  - history snapshots keep the bucket's sections (important): not fixed, stated as a non-goal of `specs/web-ui.md`:
    the snapshots record what earlier versions showed; rewriting them would falsify the history.
  - coverage report still names bucket features (nit): moved to `issues/done/readers_name_features_no_domain_publishes.md`,
    README reworded.
  - crawl could skip the pages it claims (nit): fixed, the test asserts each page was reached.
  - features of a domain missing from `domains.yaml` link to a 404 (pre-existing): moved to the same issue; WEB-125
    no longer states a general "no 404".
- not verified: the coverage-report finding was read in the code, not reproduced on a run.
- decisions needed: the history non-goal above (the alternative: filter old snapshots by the current bucket).
