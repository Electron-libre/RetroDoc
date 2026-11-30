---
priority: medium
why: 'on one of three applications a core business object (the categories of a feed reader) was left out of the docs, and an eighth of the use cases were paid for and thrown away'
---
# Keep the business resources out of the uncategorized bucket

# Goal
On Miniflux the clustering of the surface into domains got a cut answer, retried, and its retry left 11 resources
out, `category` among them. They went to `uncategorized`, whose features repeat those of the named domains and are
left out of the Markdown, after their use cases, rules and confidence were paid for. Expected: a resource that
names a business object lands in a named domain, and the features of the bucket are not generated twice.

# Findings
* 2026-11-30, Miniflux (`a5ff7e74`), deepseek-chat (`docs/findings.md` §17): the surface held 29 entities but 104
  resources, many synonyms (`entry`, `entries`, `unread entry`, `feed entry`); the domains answer was cut
  (`EOF while parsing a list at line 1 column 3426`); after the retry, `the domains left resources or entities out,
  bucketed into "uncategorized" resources=11`: `category`, `feed entry`, `feed counters`, `feed entries`,
  `feed errors`, `feed next check time`, `google reader integration`, `optional request field`,
  `subscription import`, `ui handler`, `user feeds`.
* Its 10 features (category management, bulk mark as read, feed refresh, feed unread counters, entry reading, Fever
  API, Google Reader API, OPML import, feed export, feed maintenance) repeat features of the named domains; their 26
  use cases are 13% of the run's 201.
* linkwarden, same day: 1 resource in the bucket (a mobile settings screen), 1 feature, 3 use cases.

# Approach
1. Measure on the frozen surface of the Miniflux run (no new `generate`): the domains pass alone, a few replays, to
   tell the cut answer from the clustering itself; check the `max_tokens` of the call against the size of the
   answer.
2. Candidates (combinable): fold the synonyms of a resource before the call (lemma, the entity it names); a second
   short call that places the left-out resources among the domains found; skip the features pass for a resource of
   the bucket whose entry points a named domain already holds.

# Milestone
A public beta

# Resources
* `crates/retrodoc-pipeline/src/domains/from_surface.rs` and its `//!` doc, `docs/crates/pipeline.md`,
  `specs/featureless-domains.md`, `docs/findings.md` §17.
* The saved run `beta_on_other_stacks-e1381bc-miniflux` of the runs directory (its `.log` and `.retrodoc/cache/`).

# Hints
* The domains pass is cheap (2 calls, 7.6k tokens in on Miniflux): replays cost cents; the features and use cases
  after it are what the bucket costs.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
A resource the domains clustering leaves out must reach a named domain instead of `uncategorized`, whose features
are paid for and never documented. Means: a second short call placing only the left-out resources among the named
domains (approach 2b); synonym folding (2a) and skipping bucket features (2c, the bucket's entry points are its own,
not held elsewhere) are out. Not a `max_tokens` cut: the Miniflux answer stopped at 3,426 chars with no
`finish_reason=length` warning, under the 8,192 cap.

## Plan
1. [x] Domains replay without a reference: `pass_replay domains` takes `-` as benchmark dir and its table counts the
   resources left in `uncategorized` and the domains calls; Miniflux inputs frozen from the saved run, baseline of 5
   replays (cents); verified by a unit test of the table and the measure in the ledger. (autonomous)
2. [x] Placement of the left-out resources: a second call in `domains/` (own module `placement.rs`), its request in
   the domains print; verified by internal tests with a fake LLM; makes true LOR-1 to LOR-9. (autonomous)
3. [x] Measure after: 5 replays on the frozen Miniflux inputs (and 3 on frozen linkding, no regression), finding
   in `docs/findings.md` §17 follow-up; verified by the figures in the ledger. (autonomous)
4. [x] Fixes of the `high` review: the model's own `uncategorized` domain offered to the placement, a placement
   found by folded slug or name, the corrections given to the placement, a wrong-shape answer unreadable, two
   tests tightened; verified by internal tests; makes true LOR-10 to LOR-12. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 287c1c6572ba0fb9d8d8eede9a38d4610fd4079f
- Paid replays approved: about 8 Miniflux domains replays and 3 linkding ones (cents).
- Deliverable 1 done with no code change: `pass_replay` run with a throwaway reference in the session's scratch
  directory (its scores meaningless), the bucket counted from the domains kept by `RETRODOC_KEEP_FEATURES`.
- Left-out entities stay in `uncategorized`: only the resources go through the placement call.

## Summaries

### Deliverable 1
done: Miniflux inputs frozen (`~/retrodoc-runs/frozen/miniflux`), 5 domains replays at 287c1c6.

| check | result |
|---|---|
| tests, lint, specs | not run: no code changed |
| measure | 5 runs, 1 call each, no answer cut; resources bucketed 1, 0, 0, 1, 0 of 106 (`category (label)`, `optional request field`) |

red: none
Code review: no findings (no code changed)
not verified: why the answer of the generate run was cut at 3,426 characters with no `finish_reason=length`; not reproduced in 5 runs.
decisions needed: none. The 11 resources of the run came from the retry of a cut answer; outside a cut, 0 to 1 a run, a
business object among them once: the placement call still covers both.

### Deliverable 2
done: a second call of the domains pass (`domains/placement.rs`) places the resources the clustering left out among
the named domains; only what it does not place goes to `uncategorized`; its request is in the domains print. Spec
`specs/left-out-resources.md` accepted.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes; 8 new tests, 4 older ones count the clustering calls apart from the placement |
| lint | clippy pedantic clean |
| specs | LOR-1 to LOR-9 traced, spec accepted |
| docs | `docs/crates/pipeline.md`, `docs/ARCHITECTURE.md` (diagram, pass table), `README.md` (known limit) |
| code review | `low`: no findings |

red: LOR-1, LOR-2, LOR-8, LOR-9: the left-out `webhook` stayed in `uncategorized` with one call made (LOR-3, LOR-5,
LOR-6, LOR-7 state absences the stub already met)
Code review: no findings
not verified: the placement on a real answer of the model: deliverable 3 measures it.
decisions needed: none

### Deliverable 3
done: 5 domains replays of frozen Miniflux and 3 of frozen linkding at 44d7d9f; `docs/findings.md` §17 completed.

| check | result |
|---|---|
| Miniflux | bucket empty in 5 of 5 runs (before: 2 of 5 with one resource), one placement call in run 5 |
| linkding | 6 (6-7) domains, nothing left out, judged 100% / 100% as its baseline |
| tests, lint, specs | `cardinal run project-check` passes |

red: none
Code review: 1 finding: the findings paragraph read as if the answer was and was not cut; fixed (cut mid-JSON, not at the completion limit).
not verified: a cut clustering answer (11 resources left out at once) was not reproduced.
decisions needed: none

### Deliverable 4 (fixes of the `high` review)
done: findings 2 to 7 of the `high` review fixed; spec amended (LOR-10 to LOR-12) and accepted again.

| check | result |
|---|---|
| tests, lint, specs | `cardinal run project-check` passes; 4 new tests, LOR-H1 and LOR-7 tests tightened |
| docs | `docs/crates/pipeline.md` |

red: none observed: the tests of LOR-10 to LOR-12 were written with the fixes, not before them
High review: 7 findings. Fixed: slug folding (2), the model's `uncategorized` domain (3), required `placements` (4),
corrections in the placement prompt (5), LOR-H1 test (6), LOR-7 test (7). Not fixed: (1) a failed placement call
fails the domains pass and loses the clustering answer: every pass fails on a failed LLM call, the features
placement (`features/from_surface/repair.rs`) included, and the token cap would stop the run at the next pass; the
loss is one domains call (cents).
Code review: no findings
not verified: the placement prompt with corrections against the real model.
decisions needed: none
