---
priority: low
why: 'only a hand-written pass section that repeats the provider of [llm] with a custom key variable hits it'
---
# Keep the key variable of [llm] for a pass that names the same provider

# Goal
`LlmConfig::for_pass` resets `api_key_env` to `OPENROUTER_API_KEY` whenever a `[llm.passes.<name>]` sets `provider`
without `api_key_env`, even when that provider is the one of `[llm]`. A custom key variable of `[llm]` is then lost
for that pass. Expected: the variable is reset only when the pass switches to another provider, the same guard the
model uses since `issues/done/default_model_for_the_beta.md` (SET-12).

# Findings
* 2026-11-30, `high` review of `default_model_for_the_beta`: `[llm] provider = "deepseek"`,
  `api_key_env = "MY_DS_KEY"` and `[llm.passes.roles] provider = "deepseek"`: the roles pass reads
  `DEEPSEEK_API_KEY` (`OPENROUTER_API_KEY` mapped by `OpenRouterProvider::from_config`), not `MY_DS_KEY`, and stops
  when only `MY_DS_KEY` is set. Read from the code, not met in a run.

# Approach
1. A test of `for_pass` with the case above, then reset `api_key_env` only when the pass names another provider.

# Specs
* `specs/pipeline-settings.md`: a requirement on the key variable of a pass, next to SET-12.

# Milestone
A public beta

# Resources
* `crates/retrodoc-core/src/config.rs` (`LlmConfig::for_pass`), `crates/retrodoc-llm/src/openrouter/mod.rs`
  (`from_config`).

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
A pass that names the provider of `[llm]` without its own `api_key_env` keeps the key variable of `[llm]`; only a
pass that switches to another provider falls back to the key variable of that provider. Out of scope: the model and
effort rules of SET-12, which already use this guard.

## Plan
1. [x] Key variable of a pass: `for_pass` resets `api_key_env` only when `pass.provider` differs from the one of
   `[llm]`; verified by a test of `for_pass` with the case of the findings (same provider keeps `MY_DS_KEY`, another
   provider gets its own variable); makes true SET-14. (autonomous)
2. [x] Fixes of the `high` review: the key variable follows the endpoint the pass calls (a pass that sets
   `base_url = ""` under a local `[llm]` takes its provider's variable; a pass that sets only another provider and
   stays on the local server keeps the variable of `[llm]`); SET-14 reworded, ADR 0023 noted; verified by two more
   cases of the SET-14 test; makes true SET-14. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 59ca95b45d57f280ec8d7e8aa786d640ee405ae3
- `config.rs` (1,358 lines) is over the file-size limit: the fix changes the condition of an existing branch of
  `for_pass` and adds one test to its `tests` module, no new code to place; its split is left to an issue of its own.

## Deliverable 1 summary
done: `for_pass` resets `api_key_env` only for a pass that switches to another provider; spec SET-14 accepted; doc
comment, README and `docs/crates/pipeline.md` say so.

| check | result |
|---|---|
| tests | pass (`pass_keeps_the_key_variable_of_the_provider_of_llm`) |
| lint | pass (`project-check`) |
| specs | SET-14 traced, spec `accepted` |
| docs | `update-docs`: README, `docs/crates/pipeline.md`, doc comment of `for_pass` |
| code review | see below |

red: SET-14: `left: "OPENROUTER_API_KEY"`, `right: "MY_DS_KEY"` (roles pass with `provider = "deepseek"`).

Code review: no findings.

not verified: none. decisions needed: none.

## Deliverable 2 summary
done: `for_pass` resets `api_key_env` when the pass leaves the endpoint of `[llm]` for a provider's own endpoint,
not when only the provider differs; SET-14, its scenario, README, `docs/crates/pipeline.md` and ADR 0023 follow.

| check | result |
|---|---|
| tests | pass (two cases added to `pass_keeps_the_key_variable_of_the_provider_of_llm`) |
| lint | pass (`project-check`) |
| specs | SET-14 reworded, still traced |
| docs | README, `docs/crates/pipeline.md`, ADR 0023 note, doc comment of `for_pass` |
| code review | see below |

red: SET-14: at 55b04829, `domains` (same provider, `base_url = ""` under a local `[llm]`) read `LOCAL_KEY` and
`brief` (another provider on the local server) read `OPENROUTER_API_KEY`.

`high` review findings: 1 (important, regression of deliverable 1: same provider with `base_url = ""` kept the local
key) fixed; 2 (pre-existing: another provider on the local server took that provider's key) fixed by the same rule;
3 (nit: ADR 0023 stale) fixed with a note.

Code review (low): no findings.

not verified: none. decisions needed: none.

Done: both deliverables committed; nothing left.
