---
priority: medium
depends_on: [beta_on_other_stacks]
why: 'a tester should not have to choose a model; one recommended setting, measured, avoids bad first runs'
---
# Recommend one model setting for the beta and write it at init

# Goal
`PRODUCT.md` still lists the default model (quality against cost) as an open question, and the measures use
`deepseek-chat` on the DeepSeek API. A beta tester may come with an OpenRouter key or a DeepSeek key. Expected: one
recommended setting per provider (model per pass if useful), chosen from the measures of the ledger, written by
`retrodoc init`, with its figures and typical token volume in the README.

# Findings
* 2026-11-30: the benchmark baselines are measured on `deepseek-chat` (ledger, 2026-11-03 and after).
* 2026-11-30: `PRODUCT.md`, open questions, lists the default model for hosted and local runs.

# Approach
1. Read the ledger for the measures per model; list what is measured and what is not.
2. Propose the setting per provider to the user; a missing measure is a paid run the user agrees to.
3. Write it in the default `retrodoc.toml` of `init`, in the README and in `PRODUCT.md`.

# Specs
* `specs/pipeline-settings.md`: the default of the model if it changes.

# Milestone
A public beta

# Resources
* The measures ledger, `PRODUCT.md`, `crates/retrodoc-cli/src/commands/init.rs`, `crates/retrodoc-core/src/config.rs`.

# Hints
* The same model id differs between OpenRouter and DeepSeek; check both names.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
A beta tester runs `retrodoc init --provider openrouter|deepseek` and gets the measured model for their key, no edit.
Every measure of the ledger is on DeepSeek's `deepseek-chat` (today `deepseek-flash`, DeepSeek-V4.1-Flash); the
default `anthropic/claude-sonnet-4.5` was never measured. Out of scope: a model per pass, local models, other providers.

## Plan
1. [x] `init --provider`: `init` writes the recommended model, provider and key variable of the named provider and
   prints the variable; a config with no `model` reads the model of its provider; verified by CLI tests of `init`
   and config tests; makes true SET-10, SET-11, SET-12, SET-H1, SET-H2 (spec `accepted`). (autonomous)
2. [x] Figures and docs: README (config block, cost of a typical run per provider from the ledger's tokens and the
   prices of 2026-11-30), `PRODUCT.md` (the hosted default no longer an open question), `docs/findings.md`;
   verified by reading; makes true the Goal's "with its figures and typical token volume in the README". (autonomous)

## Decisions
- Mode: autonomous
- Base commit: b44b5ad4dd7f44836fa111b17930725761d4d645
- OpenRouter model: `deepseek/deepseek-v4.1-flash`, the OpenRouter id of the measured model (question 1, recommendation taken).
- DeepSeek model: `deepseek-chat`, the name of every measure; the API lists only `deepseek-flash` now, the alias may go (question 2, recommendation taken).
- No measure through OpenRouter: the README says the same model, not measured through OpenRouter (question 3 b).

## Summary of deliverable 1

done: `init --provider openrouter|deepseek` writes the provider, its recommended model and its key variable and prints
the variable; a config with no `model` (or a pass that sets only another provider) reads the recommended model of
its provider.

| check | result |
|---|---|
| tests | pass (`init_provider.rs` 4, `config.rs` SET-12) |
| lint | pass (clippy pedantic; `init`'s options moved to `InitArgs` to keep `main` under 100 lines) |
| specs | SET-10, SET-11, SET-12, SET-H1, SET-H2 traced; `pipeline-settings.md` accepted |
| docs | README (quick start, commands, config block), `docs/tutorial.md`, `docs/dev/commands.md` |
| code review | 1 finding, not a bug (below) |

red: SET-10, SET-11, SET-12, SET-H1, SET-H2: `left: "anthropic/claude-sonnet-4.5" right: "deepseek/deepseek-v4.1-flash"`; `init --provider` refused as an unexpected argument.

not verified:
- no real call to OpenRouter or DeepSeek (question 3 b); the fake server stands in for both endpoints.
- `crates/retrodoc-core/src/config.rs` is over the file size limit (1,145 lines before, 1,243 now): not split here,
  a split is a move to make in a deliverable of its own (follow-up issue).

Code review: 1 findings
- `for_pass` resets `api_key_env` to `OPENROUTER_API_KEY` when a pass switches to `deepseek`: not a bug,
  `OpenRouterProvider::from_config` reads `DEEPSEEK_API_KEY` for `deepseek` when `api_key_env` is that default
  (`crates/retrodoc-llm/src/openrouter/mod.rs`); not fixed.

decisions needed: none.

## Summary of deliverable 2

done: README "A typical run" gives the model `init` writes per provider and the cost of the measured runs (DeepSeek
measured, OpenRouter computed from its listed prices); `PRODUCT.md` keeps only the local default open;
`docs/findings.md` section 19 records the facts and the decision.

| check | result |
|---|---|
| tests | pass (no code change) |
| lint | pass |
| specs | n/a |
| docs | README, `PRODUCT.md`, `docs/findings.md` |
| code review | no findings |

red: none

Code review: no findings

not verified:
- the OpenRouter cost range: computed, no run through OpenRouter (question 3 b).

decisions needed: none.
