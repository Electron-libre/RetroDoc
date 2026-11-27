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
2. [x] Measure (paid, after the go): at HEAD, deepseek-chat, `--series hidden --no-confidence`, one run per
   repository without the list then one with it, so the code drift since the dafea18/f95ada6 baselines does not mix
   in; audit the judge's pairs of the runs with the list into `matches.yaml`; ledger line; verified by
   `retrodoc benchmark-table` and the `reference_evidence` check on the reports. (autonomous)
3. [x] Finding: `docs/findings.md` (gap with and without the docs, per figure, against the spread of the
   baselines; which conclusions of §§ 10 to 12 change), the skill's reading notes; verified by `skill:update-docs`. (autonomous)
4. [x] Fixes of the `high` review of the issue: generic pairs left out, a job's pairs rejected, §16 re-scored and its
   claims bounded to one run a side, §12 and the skill aligned; verified by the re-score of the four runs and
   `cardinal run project-check`. (autonomous)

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

## Summary of deliverable 2
done: one `hidden` run per repository at the same binary, without then with the list (deepseek-chat,
`--no-confidence`, ~$0.9 est.); the four judges audited into `matches.yaml` and re-scored (`--saved-judge
--second-call`); ledger line of 2026-11-27.

| figure, after audit | linkding without | linkding with | Lobsters without | Lobsters with |
|---|---|---|---|---|
| domains generated | 5 | 10 | 5 | 9 |
| domains recall / precision (judged) | 83% / 100% | 100% / 90% | 86% / 80% | 86% / 100% (strict: unjudged) |
| features generated | 33 | 37 | 51 | 68 |
| features recall / precision (judged) | 92% / 91% | 92% / 89% | 95% / 88% | 97% / 81% |
| same, disputed features left out | 91% / 82% | 91% / 81% | 100% / 78% | 100% / 68% |
| narratives in business language (judge, 1 rating) | 92% | 88% | 94% | 84% |
| use cases fully in business language | 56% | 83% | 81% | 82% |
| judge's false feature pairs | 6 of 20 | 3 of 25 | 5 of 27 | 5 of 37 |

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| scoring | the four runs re-score with the audited `matches.yaml`; `reference_evidence` passes |
| docs | ledger; the finding is deliverable 3 |
| code review | below |

red: none (a measure)
Code review: no findings
not verified: the Lobsters run with the list has no judged domains (the judge proposed no pair, twice, also when
re-run): follow-up `issues/judge_no_pair_with_one_reference_left.md`
decisions needed: none

## Summary of deliverable 3
done: `docs/findings.md` §16 (the four runs, what moved, what stays valid), §12 points to it; the skill
`quality-benchmark` says what the lists changed.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| docs | findings §16 and §12, skill `quality-benchmark` |
| code review | below |

red: none (docs)
Code review: no findings
not verified: why the README halves the domains (the two briefs were not compared; §16 says so)
decisions needed: none

## Summary of deliverable 4
done: the 9 findings of the `high` review fixed. `matches.yaml`: three linkding pairs keyed on generic names and the
Lobsters `Site statistics -> Moderation` pair moved to the left-out notes, the `Inactive user content disowning`
pairs rejected (a site job); the four runs re-scored (linkding without: features judged 88% / 91%; Lobsters without:
95% / 86%; Lobsters with: strict domains 86% / 89%). §16 rewritten with them: the domains doubling and the narratives
fall stated as one run a side, not findings; the pre-audit range 85% to 92%; the unjudged cell labelled. §12 lists
the files per application; the skill no longer contradicts §16.

| check | result |
|---|---|
| tests | `cardinal run project-check` passes |
| scoring | the four runs re-score with the corrected `matches.yaml` |
| docs | findings §12, §16, skill `quality-benchmark`, ledger |
| code review | below |

red: none (docs and benchmark data)
Code review: no findings
not verified: none
decisions needed: none
