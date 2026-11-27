---
priority: medium
why: 'every hidden figure of linkding and Lobsters so far was measured with their README read; the comparisons between settings stay valid, the absolute figures do not'
---
# Hide the root Markdown files of the linkding and Lobsters baselines

# Goal
The `hidden` series is meant to measure the docs RetroDoc writes from code alone, but it only empties
`existing_docs_paths`: the brief still reads every Markdown file of the root (`signals::root_markdown`). The linkding
and Lobsters `hidden` baselines therefore read their README and more. Expected: a `hidden.txt` for both, new
`hidden` baselines, and the size of the gap with the old ones written as a finding.

# Findings
* 2026-11-19 (`docs/findings.md` §12): the cached sources hold, at the root, `README.md`, `CHANGELOG.md`,
  `SECURITY.md` (linkding) and `README.md`, `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `SECURITY.md`,
  `sister_sites.md` (Lobsters); all feed the brief of a `hidden` run.
* `benchmark/vingilot/hidden.txt` and `benchmark.rs hide-intent` already do it for Vingilot; no list, no change.
* Lobsters' `about` page (`app/views/about/about.html.erb`) is a source of its reference's evidence: a view, not a
  doc; it stays.

# Approach
1. List the intent of each repository at its pinned commit: the root Markdown files, the docs folders the walker
   sees; decide what an inherited project would still have (a README?) and write it in each `hidden.txt`.
2. Estimate, then with the user's go, one `hidden` run per repository; compare with the last baselines of the
   ledger (domains, features, narratives), audit the new judge's pairs.
3. Write the finding; say which earlier conclusions change.

Instead of a list per repository (the `high` review of the Vingilot issue): a general rule of the `hidden` series
(drop every root Markdown file and the docs paths `init` detects), or a pipeline switch that turns `root_markdown`
off; it fixes every repository at once and cannot go stale. Weigh it at step 1 against what a list keeps (a README
an inherited project would have).

# Milestone
Read by someone taking an application over

# Resources
* `docs/findings.md` §12, skill `quality-benchmark` (`hidden.txt`), the measures ledger.
* `crates/retrodoc-ingest/src/signals/mod.rs` (`root_markdown`).

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-27

## Understanding
Make the linkding and Lobsters `hidden` series read code alone, as Vingilot's does: a `hidden.txt` each, then
measure how far the figures move once the README and the other docs are gone, and write it as a finding.
Means: a list per repository (the mechanism exists, the pinned commits cannot drift, a stale path fails the run),
not a general rule nor a pipeline switch (product code for a benchmark need). The about page stays.

## Plan
1. [x] Lists: `benchmark/linkding/hidden.txt` (README.md, CHANGELOG.md, SECURITY.md, docs) and
   `benchmark/lobsters/hidden.txt` (README.md, AGENTS.md, CLAUDE.md, CONTRIBUTING.md, SECURITY.md, sister_sites.md,
   docs, .github/ISSUE_TEMPLATE, .github/pull_request_template.md); the skill `quality-benchmark` no longer says they
   have none; verified by `benchmark.rs hide-intent` on a clone of each cached source at its pinned commit (no stale
   path, every root Markdown file gone). (autonomous)
2. [ ] Measure (paid, after the go): at HEAD, deepseek-chat, `--series hidden --no-confidence`, one run per
   repository without the list then one with it, so the code drift since the dafea18/f95ada6 baselines does not mix
   in; audit the judge's pairs of the runs with the list into `matches.yaml`; ledger line; verified by
   `retrodoc benchmark-table` and the `reference_evidence` check on the reports.
3. [ ] Finding: `docs/findings.md` (gap with and without the docs, per figure, against the spread of the
   baselines; which conclusions of §§ 10 to 12 change), the skill's reading notes; verified by `skill:update-docs`.

## Decisions
- Mode: autonomous
- Base commit: b04b7aa486dbbad510cd93a20518ad54c67c9240
- README removed too in `hidden` (consistent with Vingilot: the series measures code alone).
- Measure: at HEAD, 1 `hidden` run per repository without the list then 1 with it, deepseek-chat, `--no-confidence`
  (~$1.5, go given 2026-11-27).
- Lobsters' `.github` templates (issue, pull request) are removed too.

## Summary of deliverable 1
done: `hidden.txt` for linkding and Lobsters; the skill `quality-benchmark` and the docs map say the three
applications have one.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| lists | `benchmark.rs hide-intent` on a fresh clone of each cached source: exit 0, no `.md`/`.mdx` left in the clone |
| docs | skill and `.claude/update-docs-map.md` (new row: benchmark inputs) |
| code review | below |

red: none (data files and docs; the check of `hide-intent` stands in)
Code review: no findings
not verified: none
decisions needed: none
