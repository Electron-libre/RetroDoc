---
priority: high
depends_on: [price_in_the_estimate]
why: 'a beta tester with their own key needs a bound they set, not an estimate they read'
---
# Stop a run before it spends more than a cap the user sets

# Goal
The estimate is a range extrapolated from other applications and can miss; a tester on an application unlike the
measured ones can pay more than expected. Expected: a cap in dollars (`--max-cost`, and a key of `retrodoc.toml`)
that `generate` (and `ask`, `chat`, `ui --ask`) checks as it goes, stopping cleanly when the next calls would pass
it, the work done kept so a later run resumes from there.

# Findings
* 2026-11-30: the bounds of a run today are `--max-files`, `--no-confidence` and `--confidence-sample`; none is in
  money.
* 2026-11-30: an interrupted `generate` already resumes where it stopped (`specs/rerun.md`).

# Approach
1. Decide at the plan: refuse to start when the low bound of the estimate passes the cap, stop during the run when
   the spent amount plus the calls in flight would pass it, or both.
2. The stop goes through the path of an interruption, so the resume of `specs/rerun.md` holds, and the recap says the
   cap stopped the run and what is left to do.
3. A model with no known price cannot be capped: refuse the cap with a clear message rather than ignore it.

# Specs
* A new requirement in `specs/run-estimate.md` or `specs/pipeline-settings.md`, to choose at step 1.

# Milestone
A public beta

# Resources
* `specs/rerun.md`, `specs/run-estimate.md`, `specs/token-accounting.md`, `docs/crates/pipeline.md`.

# Hints
* The concurrency of `llm.concurrency` lets calls be in flight when the cap is reached; count them.
