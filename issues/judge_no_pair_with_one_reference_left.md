---
priority: low
why: 'a judged row read n/a on one run of four; the strict figures stay complete and the audit fills the gap by hand'
---
# Tell a judge with nothing to pair from a failed judge call

# Goal
The judge marks a kind unjudged when its call proposes no pair after a second answer (BSC-10, BSC-12), whatever the
reason. When the hand pairs already cover all but one or two reference items, the judge is offered only those
(BSC-4) and "no pair" can be the right answer; the run then loses its judged figures of that kind. Expected: a run
whose judge answered "no pair" on purpose keeps its judged figures; only a failed call (empty or unparseable answer,
every proposal dropped) leaves the kind unjudged.

# Findings
* 2026-11-27, Lobsters (ceb5e71), deepseek-chat, `hidden` series with `benchmark/lobsters/hidden.txt`
  (`issues/done/hide_the_root_markdown_of_the_benchmark_baselines.md`): 6 of the 7 reference domains were covered by
  `matches.yaml`; the judge, offered the generated domains and only Syndication, proposed no pair, twice, and again on
  a re-run of the judge (`retrodoc benchmark --judge`). `Domains recall (judged)` read `n/a` while the strict figures
  (86% / 78%, then 86% / 100% after the audit) were complete. Syndication is right to stay uncovered in that run
  (Mastodon and webmentions sit under a domain whose pair to Syndication was rejected).

# Approach
1. Let the judge answer "no pair" explicitly (a field of the structured answer), and count only an empty or
   unparseable answer as a failure.
2. Or: when the hand pairs cover the reference items offered but one or two, read a second empty answer as "no
   pair" and score the kind as judged (the strict pairs then make the judged figures).
3. Either way, amend BSC-10 and BSC-12 first.

# Specs
* `specs/benchmark-scoring.md`: BSC-10, BSC-12 amended.

# Milestone
Read by someone taking an application over

# Resources
* `crates/retrodoc-bench/src/benchmark/judge.rs` (the second call, `UnjudgedKinds`).
* `specs/benchmark-scoring.md` (BSC-4, BSC-10 to BSC-13).
* `issues/done/judge_silently_proposes_no_feature_pair.md`, `issues/done/unjudged_kinds_in_replays_and_summary.md`.
