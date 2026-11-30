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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
A cap in tokens (`--token-cap`, `[llm] token_cap`) that `generate`, `ask`, `chat` and `ui --ask` check before each
call, reserving room for the calls in flight; reaching it stops the command through the path of a refused key, so a
`generate` resumes (RER-5). Spec: `specs/token-cap.md` (CAP). Out of scope: prices, a budget over several runs.

## Plan
1. [x] Cap in the accounting: `retrodoc-llm/src/usage/cap.rs` (new module), the tracker reserves one call per call in
   flight, refuses a call with `LlmError::TokenCap` (`refuses_every_call`), stops at an answer without usage; verified
   by unit tests of the tracker with fake providers; makes true CAP-2, CAP-6, CAP-8 (autonomous). CAP-7 and CAP-11 are traced by the end-to-end tests of deliverable 2.
2. [x] Flag and key: `[llm] token_cap` (a field only in `config.rs`, over the file limit), `--token-cap` on
   `generate`, `ask`, `chat`, `ui`, the cap set on the tracker; `generate` refuses to start past the low bound of its
   estimate and its error names the pass stopped in and the passes not reached (new `generate/cap.rs`, `mod.rs` over
   the file limit gets one call); verified by end-to-end tests through the binary against the fake server of
   `first_run_errors.rs`; makes true CAP-1, CAP-3, CAP-4, CAP-5, CAP-10, and CAP-7, CAP-11 (autonomous).
3. [x] `chat` ends on the cap, `ui --ask` refuses each question with the error on the page; verified by
   `tests/chat.rs` and `tests/ui_ask.rs`; makes true CAP-9, CAP-12 (autonomous).
4. [x] Fixes of the `high` review of the issue: the `--force` wipe after the check of CAP-5, a call past the cap
   waits for the calls in flight, an answer of zero tokens gives no reserve, the gate closed after an answer without
   usage, the pass of the refusal kept, the messages worded for the commands without the flag, the heartbeat under
   the usage counter; verified by unit tests of `usage/cap.rs` and `tests/token_cap.rs`; amends CAP-5, CAP-6, CAP-8 (autonomous).

## Decisions
- Mode: autonomous
- Base commit: 724d8d978f7a7d8820824cffbef141c4f3efc09c
- One cap on the total of prompt and completion tokens (not one per kind).
- Under a cap, an answer without usage stops the command (not a warning).

## Deliverable 1: summary
done: `UsageTracker::set_cap` and `usage/cap.rs` hold each call to the cap with a reserve per call in flight; a refused
call fails unsent with `LlmError::TokenCap`, an answer without usage under a cap with `NoUsageUnderCap`, both
`refuses_every_call`.

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass |
| specs | pass (CAP draft) |
| docs | `docs/crates/llm.md` |
| code review | no findings |

red: CAP-2, CAP-6, CAP-8: `called Result::unwrap_err() on an Ok value` (no call refused), starts `[0ns, 0ns, 0ns]` instead of `[0ns, 10ms, 10ms]`

Code review: no findings

not verified: none

decisions needed: none

## Deliverable 2: summary
done: `[llm] token_cap` and `--token-cap` (on `generate`, `ask`, `chat`, `ui`) cap the tracker, the flag first;
`generate` refuses a run whose estimate passes the cap at its low bound, and its error of the cap names the pass
stopped in, the estimated passes not reached and that it resumes; the fake server of the tests can report usage.

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass (`main` split: `confidence` helper, `Command::tracker`) |
| specs | pass (CAP draft, CAP-9 and CAP-12 left to deliverable 3) |
| docs | `README.md`, `docs/tutorial.md`, `docs/ARCHITECTURE.md`, `docs/crates/render-mcp-cli.md`, doc comment of `token_cap` |
| code review | 1 finding, not fixed (see below) |

red: CAP-H1, CAP-1, CAP-2, CAP-3, CAP-4, CAP-5, CAP-7, CAP-10, CAP-11: `error: unexpected argument '--token-cap' found`, and with `token_cap = 1` in `retrodoc.toml` the run went on

Code review: 1 finding
- `refuse_past_estimate` refuses `generate --dry-run`: not fixed, a dry run still makes every LLM call (only the docs
  are not written, the cache is updated), so the cap applies to it.

not verified: none

decisions needed: none

## Deliverable 3: summary
done: `chat` ends on a refusal of the token cap (`LlmError::ends_the_capped_command`) after printing it, with its
recap; `ui --ask` already showed the refusal on the page of each question asked after the cap, now proven; the spec
is `accepted`.

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass |
| specs | pass (CAP accepted, every requirement traced) |
| docs | `README.md`, `docs/crates/render-mcp-cli.md` |
| code review | no findings |

red: CAP-H2, CAP-9: `assertion left == right failed` (the refusal printed for each question left, the chat going on); CAP-12 passed at once (the page already showed any error of a question)

Code review: no findings

not verified: none

decisions needed: none

## Deliverable 4: summary
done: the fixes of the `high` review of `724d8d97..0ab00ad6` (8 findings).

| finding | outcome |
|---|---|
| `generate --force` wiped the caches before the refusal of CAP-5 | fixed: `force::clear_caches` runs after the check (`open.rs` keeps the move of an older cache) |
| a call past the cap refused while calls are in flight, a later call then dropped in flight | fixed: it waits, refused only with none in flight (CAP-6 amended) |
| `ui --ask` kept sending calls after an answer without usage | fixed: the gate closes, every next call refused unsent (CAP-8 amended) |
| an answer of zero tokens gave a reserve of zero | fixed: it gives none, the calls stay one at a time |
| the error of CAP-4 could name the wrong pass | fixed: the pass is kept at the refusal (`refused_pass`) |
| the messages named `--token-cap` for commands without it | fixed: worded by where the cap is set |
| `ui --token-cap` without `--ask` accepted | not fixed: no LLM call to cap, the flag is harmless there |
| calls held by the cap logged as a slow LLM | fixed: `UsageProvider` now wraps `HeartbeatProvider` |

| check | result |
|---|---|
| tests | pass (`cardinal run project-check`) |
| lint | pass |
| specs | pass (CAP accepted, CAP-5, CAP-6, CAP-8 amended) |
| docs | `docs/crates/llm.md`, `docs/crates/render-mcp-cli.md`, `docs/ARCHITECTURE.md` (wrapper order) |
| code review | no findings |

red: CAP-4, CAP-5, CAP-6, CAP-8: `left: Some("features") right: None`, `Err(TokenCap { used: 6000, cap: 10000 })`, starts `[0ns, 10ms, 10ms]` instead of `[0ns, 10ms, 20ms]`, `left: 2 right: 1` calls sent after an answer without usage, `--force removed the saved results of a refused run`

Code review: no findings

not verified: no run against a real provider (DeepSeek, OpenRouter): the cap is proven against the fake server only.

decisions needed: none
