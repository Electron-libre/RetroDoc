---
priority: medium
depends_on: [default_model_for_the_beta]
why: 'every config init writes for DeepSeek names an alias the API no longer lists; its retirement breaks the first call of every tester'
---
# Measure deepseek-flash and write it at init before deepseek-chat goes

# Goal
`init --provider deepseek` writes `deepseek-chat`, the name every measure ran under. On 2026-11-30 the DeepSeek API
lists only `deepseek-flash` (DeepSeek-V4.1-Flash, effort `high` by default) and `deepseek-v4-pro`: `deepseek-chat`
still answers, as `deepseek-flash`, but it is an alias that may be retired. Expected: the tokens and the quality of
`deepseek-flash` known, and `init` writing it (with the `reasoning_effort` it needs) once it matches the measures.

# Findings
* 2026-11-30: `GET /models` of the DeepSeek API lists `deepseek-flash` and `deepseek-v4-pro`, not `deepseek-chat`;
  the run logs say "deepseek-chat (served as deepseek-flash)" since 2026-10-27 (ledger).
* 2026-11-30: `deepseek-flash` announces the effort levels `low`, `high`, `max`, default `high`: whether it thinks,
  and how many tokens that adds, is not measured.

# Approach
1. A probe (cents, the user's go): one structured call under each name, with and without `reasoning_effort`,
   comparing reasoning and completion tokens.
2. If the default thinks: a replay of the features pass on frozen linkding under `deepseek-flash` with the effort
   that matches `deepseek-chat`, against its baseline.
3. Switch `DEEPSEEK_MODEL` (and the recommended `reasoning_effort` if any), the README and the findings.

# Specs
* `specs/pipeline-settings.md`: the table of SET-10 and SET-12.

# Milestone
A public beta

# Resources
* The measures ledger, `docs/findings.md` section 19, `crates/retrodoc-core/src/config.rs` (`DEEPSEEK_MODEL`),
  the skill `quality-benchmark`.

# Hints
* Still ask the user before any paid run; reuse a measure of the ledger at the same code, model and inputs.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
Know whether `deepseek-flash` (no effort, then `low`) spends the tokens and gives the quality of `deepseek-chat`,
then make `init --provider deepseek` write `deepseek-flash` and the effort that matches (SET-10, SET-12, SET-13).
Out of scope: the effort through OpenRouter, a full benchmark, `deepseek-v4-pro`.

## Plan
1. [x] Probe: one structured call under `deepseek-chat` and `deepseek-flash` at each effort, reasoning and
   completion tokens from `usage`; script in `$TMPDIR`, under $0.01; verified by the ledger line and
   `docs/findings.md` section 19. (autonomous)
2. [x] Switch: `DEEPSEEK_MODEL = "deepseek-flash"`, `reasoning_effort = "none"` written by `init` (SET-13), the table
   of SET-12, README, tutorial, the skill `quality-benchmark`, findings section 19; verified by `init_provider.rs` and
   the config tests (SET-10, SET-12, SET-13); makes true SET-10, SET-12, SET-13. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: ff793ba1
- Paid runs: go for the probe, then the features replays only if `deepseek-flash` thinks by default (~$0.2).
- Effort written by `init`: settled by the measure, no line if the default matches `deepseek-chat`, else `low`.
- 2026-12-01, after the probe (user): the features replays are dropped: `deepseek-flash` with
  `reasoning_effort = "none"` sends the request of the alias (same prompt tokens, no reasoning), a replay would
  measure the spread only. The effort written is `none` (`low` still thinks).
- The skill `quality-benchmark` switches to `deepseek-flash` and the effort with `init`.

## Summary of deliverable 1
done: probe of the efforts of `deepseek-flash`, table in `docs/findings.md` section 19, ledger line; spec draft.

| check | result |
|---|---|
| tests, lint | `project-check` green |
| specs | `check-specs`: no problem on SET, the clarification settled |
| code review | low, clean |
| docs | findings section 19 |

red: none

Code review: no findings

not verified: nothing

decisions needed: none

## Summary of deliverable 2
done: `init --provider deepseek` writes `deepseek-flash` and `reasoning_effort = "none"`; the error that points a
DeepSeek key to its provider names that effort; the replays of `retrodoc-bench` and the quality benchmark send it;
README, tutorial, PRODUCT, issue templates, findings section 19; spec SET `accepted`.

| check | result |
|---|---|
| tests, lint, specs | `project-check` green, `just test-skill-scripts` green |
| docs | `update-docs`: README, tutorial, PRODUCT open question, issue templates, findings 19 |
| sizes | 171 lines; `config.rs` (1,302) and `docs/findings.md` (1,183) were already over 800: not split here, the change adds 25 and 5 lines to them |
| code review | low: 1 finding, fixed; low on the fix: 1 finding, fixed |

red: SET-10, SET-12, SET-13, SET-H1: `left: "deepseek-chat" right: "deepseek-flash"`, `init_writes_the_provider_its_model_its_effort_and_its_key_variable` and `a_deepseek_key_runs_after_init_with_the_recommended_deepseek_model` failed on the model and the missing `reasoning_effort`


Code review: 2 findings
- `provider = "deepseek"` with no `model` read `deepseek-flash` with no effort, so a thinking model: fixed, a
  model left to the provider goes with its recommended effort, in `[llm]`, in a pass that switches provider and in
  `OpenRouterProvider::from_config`; SET-12 and its scenario amended to say so, a model named by hand keeps the
  server's default (non-goal).
- a pass switching provider dropped a `reasoning_effort` set in `[llm]`: fixed, the recommended effort only fills an
  effort neither the pass nor `[llm]` names; SET-12 says so, a test covers it.

not verified: a whole `generate` against the DeepSeek API under `deepseek-flash` + `none` (the probe showed the
request equals the alias's, one call each, `deepseek-chat` + `none` accepted too)

decisions needed: none
