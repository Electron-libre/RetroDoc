---
name: quality-benchmark
description: Measure the quality of the generated functional docs against a hand-written reference on a public repository (recall and precision of domains and features, business-language narratives, cost), with the repo's own docs hidden then shown, and compare with the previous benchmark. Use when asked to benchmark quality, to know whether a pipeline change makes the docs better, or before and after a step of the redesign (ADRs 0019 to 0023).
---

# Quality benchmark

**Two levels.** To compare a change in one pass (a prompt, a setting, a model for that pass), replay that
pass alone on frozen inputs first: a few cents and a few minutes, without the variation of the passes
upstream (see "Replay one pass" below). The whole-run benchmark that follows stays the final check.

## Ledger of measures

Measures cost money (hosted runs) or hours (local runs). `~/retrodoc-runs/LEDGER.md`, outside git, lists what
was measured (date, commit, issue, repository, model, command, runs, cost, key figures, artifacts), the
artifacts to keep and the planned measures.

- **Before** a replay or a benchmark, read it: a measure of the same pass with the same model and the same
  frozen inputs is reusable when the working tree is clean and
  `git diff <its commit>..HEAD -- crates/retrodoc-pipeline/src/<module> crates/retrodoc-bench/examples/pass_replay.rs crates/retrodoc-bench/src/benchmark crates/retrodoc-llm benchmark/<repo>`
  is empty (`<module>` is the pass's directory: `use_cases` for `use-cases`; for a measure older than the move
  to `retrodoc-bench`, which changed only import lines, run it up to `25efa2d` with the old paths
  `crates/retrodoc-pipeline/examples/pass_replay.rs crates/retrodoc-pipeline/src/benchmark`, then from `c3988a1`
  with the new ones); a change elsewhere in the
  pipeline that the pass reads (shared prompts, parsing) also counts. Reuse it instead of running again, and
  check the planned measures for other issues one run can serve. A paid run still needs the user's go, with
  its estimated cost.
- **After**, append its line (the commit you ran at, the frozen inputs' commit, the figures, where the outputs
  are), add what must be kept to the reusable artifacts, and update the planned measures.
- Name ad hoc output directories and files `<issue stem>-<short commit>-<n>` in `~/retrodoc-runs`.

`skill:smoke-test` checks that `generate` is robust; this checks that what it writes is right. The
reference is written by hand per repository in `benchmark/<repo>/reference.yaml` (purpose, actors,
domains, features, a sample of use cases and rules, the pinned commit) and the hand-written pairs in
`benchmark/<repo>/matches.yaml`. Only **public** repositories go in the benchmark (Vingilot: public once its author
publishes it; until then its cached source `retrodoc-benchmark-vingilot/source` is cloned over SSH beforehand).

Each feature of the linkding and Lobsters references cites its `evidence` (`doc`: a heading of the repo's
human-written docs, `url`: a maintainers' page, `code`: a file), and `disputed` marks the features an independent
draft did not hold (spec `benchmark-reference-evidence`; checked 2026-11-03, `checked:` of each reference). No
human checked them: the evidence and the blind second draft stand in. After editing a reference, and with the
figures of a benchmark, run the check; it fails on a cited path or heading missing at the pinned commit and prints
the feature figures of the given reports without the disputed features, the error bar the reference adds (a
report scored against another version of the reference is skipped; the checkout must be at the pinned commit):

```sh
cargo run -q -p retrodoc-bench --example reference_evidence -- benchmark/<repo>/reference.yaml \
  ~/retrodoc-runs/retrodoc-benchmark-<repo>/source [<dir>/<series>/run-*.json]
```

A feature added to a reference has no pair in the saved `judge.yaml`: pair the generated names of the kept runs
that hold it in `matches.yaml` before comparing; a feature renamed, merged or split leaves pairs to an unknown name,
in `matches.yaml` and in the saved `judge.yaml` (keep a `.orig`), that fail the scoring until rewritten.

Two applications decide whether a setting wins: `linkding` (Python/Django) and `lobsters` (Rails). Compare a
setting on both: a gain on one only is not yet a gain. `vingilot` (Rust) has the one reference its author
checked item by item, and the most written intent to hide (`hidden.txt`): read it as a check of the absolute
level (`docs/findings.md` §12), not yet as a third vote between settings. `delivery_router` (9 files) is a **smoke repository
only**: its figures saturate (100% recall), it separates no two settings.

## Run

```sh
just benchmark benchmark/<repo>/reference.yaml                 # 1 run per series
just benchmark benchmark/<repo>/reference.yaml --runs 3        # the spread needs 3 at least
just benchmark <reference> --local hybrid                      # the hybrid llama-server (default: `igpu`, the Ollama iGPU instance)
just benchmark <reference> --local hybrid --timeout-secs 1800  # HTTP timeout of the local model (default: RetroDoc's, 900 s for a loopback URL)
just benchmark <reference> --model <m> --base-url <u>          # another model or server (overrides the `--local` values; on another host than loopback, add `--timeout-secs`: the default is 120 s)
just benchmark <reference> --provider deepseek --runs 3 --no-confidence   # hosted: key in .env, about $0.30 per linkding run, $0.45 per lobsters run
just benchmark <reference> --series hidden                     # one series only
just benchmark <reference> --writing-temperature 0.7           # another temperature on the writing passes (brief, domains, features, use-cases, rules); they are at 0 by default (ADR 0031)
```

It takes minutes to hours per run (2 series × N runs), so launch it with `run_in_background` and read
the logs in `~/retrodoc-runs/retrodoc-benchmark-<repo>/<timestamp>/<series>/run-<n>.log`. Same local LLM rules as
the smoke test (Ollama on `:11435`, or the faster hybrid llama-server on `:11437`, large context, don't run two at once).
The benchmark turns the rules pass off (`[pipeline] rules = false`): it does not judge the rules; `pass_replay rules` measures them.

What `benchmark.rs run` does: clones the repository of the reference at its pinned commit (cached in
`~/retrodoc-runs/retrodoc-benchmark-<repo>/source`); for each series, `hidden` (the repo's own docs left out of
`ingest.existing_docs_paths`) then `shown`, and each run, clones afresh, runs `retrodoc init`, in a `hidden` clone
removes the paths of `benchmark/<repo>/hidden.txt` when the file exists, then runs `generate` and `retrodoc benchmark --judge --out run-<n>.json`; then `retrodoc benchmark-table` writes
`table.md` with the mean, range and number of runs of each figure and its change against the previous
benchmark of the same repository.

`existing_docs_paths` does not hide everything: the brief reads every Markdown file of the repo's root whatever it
says (README, CHANGELOG, AGENTS.md...), and the walker sees the other Markdown files. A `hidden.txt` (one path per
line, files or folders, `#` comments) lists the repo's intent to take out of the `hidden` clones (root Markdown
files, specs, ADRs, issues); a path the clone lacks fails the run (a stale list). Each of the three applications has
one (linkding and Lobsters since 2026-11-27): their `hidden` runs measured before read their root Markdown files
and docs. One run a side moved no features figure beyond the spread; the domains count and the narratives rating
moved more, from one run (`docs/findings.md` §16): compare those only with runs of the same list.

## Reading the table

The model renames domains and features on every run, so pairs written by hand cover only part of what
a later run generates. The figures are therefore read like this:

- **(judged)** figures: the hand-written pairs, equal names, **and the LLM judge's proposals**, less the
  ones `matches.yaml` rejects. They are the main figures. The judge shares the biases of the model that
  generated the docs, hence the audit below.
- **Judge's domain / feature pairs not audited**: the proposals that are neither a hand pair nor a rejected
  one. The judged figures rest on them unchecked: at 0, a judged figure is a hand figure.
- **Narratives in business language (judge)** and **use cases fully in business language (score 1)**: the
  two measures to follow. The mean of the deterministic score saturates near 95% and hides differences.
  A run whose judge's rating is more than 25 points off its self-rated business-language score is left out
  of the judge's row and named under the series (`specs/benchmark-narrative-rating.md`): rate it again
  (`retrodoc benchmark --judge`: the whole judge again, its pairs included, about 8 calls on 70 use cases)
  before reading it; `retrodoc benchmark` prints the
  rating of each batch of 20 to tell a bad batch from a bad rating. A batch more than 50 points below the
  median of the others is rated twice more and keeps its middle rating, the batch line showing each of them
  (BNR-6): two calls more per such batch; on Lobsters, whose last two batches are technical use cases, 0 to 2
  batches, up to 4 calls.
- **no suffix** (strict): the hand-written pairs and equal names only. An audited floor, which rises as
  verified pairs are added to `matches.yaml`.
- A change smaller than the range between runs is noise, not progress. One run is a sample, not a
  measure: use `--runs 3` at least before concluding.

## Audit (after each benchmark)

1. Pick one run out of three per series and read the judge's pairs in
   `~/retrodoc-runs/retrodoc-benchmark-<repo>/clones-<timestamp>/<series>-<n>/.retrodoc/benchmark/judge.yaml`
   (they are also the ones the table counted in `(judged)`).
2. For each pair, check it against `reference.yaml` (descriptions included, not only the names): same
   business capability, or not? Count the false ones: that is the error rate of the judge, to report
   next to the table.
3. Copy the pairs you checked and find right into `benchmark/<repo>/matches.yaml` (the pairs of a
   `domains:` and a `features:` list: `generated` is the model's name, `reference` a name of
   `reference.yaml`). Never copy a pair you did not check. A pair naming an unknown reference name
   makes the next run fail on purpose. A generated feature that holds several reference features
   (one "voting and flagging" for upvote and flag) gets one pair for each: it counts for each in recall,
   once in precision. The pairs you find wrong go to its `rejected:` list (`domains:` and `features:`,
   with the reason as a comment): the judged figures then leave them out. A pair right in the run but
   too generic to key on its name stays out of both, noted in the header.
4. A narrative the judge rated as technical is worth reading too: if the rating is wrong, say so in the
   report; there is no file to correct it.

## After the run

- Report the table, the number of runs and what moved beyond the spread.
- Compare only with figures scored by the same scoring code. `benchmark-table` shows no change of recall,
  precision and the judge's rating against runs of another `SCORING_VERSION` (bump it in `matching.rs` when the
  scoring or the judge changes what counts) or of none (saved before it existed) and says so under the series.
  The feature recalls of the ledger recorded before a generated feature could count for several reference
  features (spec `benchmark-scoring`) are lower by up to 19 points. Re-score each saved clone instead, no LLM:
  `retrodoc benchmark --path <clone> --reference <ref> --saved-judge --out <dir>/<series>/run-<n>.json`.
  A `judge.yaml` saved before scoring version 5 lacks the judge's second call (its judged precision falls as
  `matches.yaml` grows; the re-score says so): add `--second-call` to make only that call (cents a run).
- A `FAIL` line (generate or benchmark failed in a run) is a finding: read the log around the first
  `WARN`/error. A run that failed is missing from the table, which says so in its `Runs` column.
- Don't commit the clones, logs or tables (they live in `~/retrodoc-runs`); commit reference and match files only.

## Replay one pass (the first level)

The frozen inputs of a repository live in `~/retrodoc-runs/frozen/<repo>/` (`manifest.yaml`: the model that
wrote them, the commit, the run they come from and the origin of the domains, features and use cases that a
replay froze; `cache/`: the artifacts). `freeze_inputs` makes them from a complete run; the replays of
the `use-cases` and `rules` passes read the code of the tree at `manifest.source_run`, so keep that run.

```sh
set -a; . ./.env; set +a
cargo run -q -p retrodoc-bench --example pass_replay -- <domains|features|use-cases|rules> \
  ~/retrodoc-runs/frozen/<repo> benchmark/<repo> deepseek-flash 3
```

Replay a pass 3 times at least, on linkding and on lobsters, once with the setting kept and once with the setting changed, and compare
the means and ranges: a difference inside the range is noise. Domains and features are scored against
`reference.yaml` strictly and with the judge's pairs (the strict figure is near zero, the models rename
everything: read the judge columns); use cases report their number and the business language by the judge and
by the deterministic score; rules report the rules stated and the rules of the reference a generated rule
states. Calls, tokens and seconds of the pass alone come with each. A change in the output of an upstream pass
asks for new frozen inputs (`--freeze-first` on `domains`, `features` and `use-cases`, in that order, rewrites
the frozen artifact of the `surface` path from the first run); say which model wrote them. The judge is the
model of the replay, so it shares its biases: use the figures to compare settings, not as absolute values.

## The answers of `retrodoc ask`

`benchmark/<repo>/questions.yaml` holds questions with known answers (spec `ask-question-set`): documented ones
naming the reference feature that answers them, undocumented ones naming the words of what the application does not
do. Check it after editing it or the reference (no LLM), then ask it on a saved run of the benchmark (paid, about
$0.19 on linkding for both variants; `--dry-run` prints the groups first, `--rejudge` judges the saved answers again):

```sh
cargo run -q -p retrodoc-bench --example question_set -- benchmark/<repo>/questions.yaml \
  benchmark/<repo>/reference.yaml ~/retrodoc-runs/retrodoc-benchmark-<repo>/source
set -a; . ./.env; set +a
cargo run -q -p retrodoc-bench --example ask_replay -- <saved run> benchmark/<repo> deepseek-flash \
  ~/retrodoc-runs/<issue>-<commit>-<n>
```

Read the `uncovered` group (questions whose feature the run's docs miss) for what the code tools bring, and the
`undocumented` group for answers that invent. Write a question by the method of `issues/done/ask_question_set.md`,
never one to review by hand.
