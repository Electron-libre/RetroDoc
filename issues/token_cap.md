---
priority: high
why: 'a beta tester with their own key needs a bound they set, not an estimate they read'
---
# Stop a run before it uses more tokens than a cap the user sets

# Goal
The estimate of `generate` is a range of calls and tokens extrapolated from other applications and can miss; a tester
on an application unlike the measured ones can use more tokens than expected. RetroDoc gives tokens only, each tester
converting them with the prices of their own plan (ADR 0015). Expected: a cap in tokens (a flag, and a key of
`retrodoc.toml`) that `generate` (and `ask`, `chat`, `ui --ask`) checks as it goes, stopping cleanly when the next
calls would pass it, the work done kept so a later run resumes from there.

# Findings
* 2026-11-30: the bounds of a run today are `--max-files`, `--no-confidence` and `--confidence-sample`; none is in
  tokens.
* 2026-11-30: an interrupted `generate` already resumes where it stopped (`specs/rerun.md`).
* 2026-11-30: the tokens counted are those the server reports; a call without a `usage` block is counted apart
  (ADR 0015), so a cap on reported tokens is a lower bound on such a server.

# Approach
1. Decide at the plan: one cap on the total, or prompt and completion tokens apart (their prices differ at most
   providers); refuse to start when the low bound of the estimate passes the cap, stop during the run when the used
   tokens plus the calls in flight would pass it, or both.
2. The stop goes through the path of an interruption, so the resume of `specs/rerun.md` holds, and the recap says the
   cap stopped the run and what is left to do.
3. A server that reports no usage cannot be capped: say so at the first call without usage rather than ignore it.

# Specs
* A new requirement in `specs/run-estimate.md` or `specs/pipeline-settings.md`, to choose at step 1.

# Milestone
A public beta

# Resources
* `docs/adr/0015-token-accounting-kept-apart-from-the-docs.md`.
* `specs/rerun.md`, `specs/run-estimate.md`, `specs/token-accounting.md`, `docs/crates/pipeline.md`.

# Hints
* The concurrency of `llm.concurrency` lets calls be in flight when the cap is reached; count them.
