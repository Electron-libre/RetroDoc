---
priority: high
why: 'beta testers pay the LLM calls with their own key; a token count does not tell them what a run will cost'
---
# Show the estimate and the recap of a run in dollars

# Goal
`generate` prints an estimate of calls and tokens before its first LLM call and a recap at the end, tokens only, no
price (ADR 0015, `specs/run-estimate.md`). A beta tester pays with their own key and must know, before the run, what
it will cost them. Expected: the estimate and the recap give an amount per pass and in total, for the models the
run uses, with where the prices come from and how old they are.

# Findings
* 2026-11-30: ADR 0015 dropped a price key: one price pair cannot be right with several models, and a per-model
  table would duplicate provider price lists that change.
* 2026-11-30: no code of the workspace knows a price; amounts in the ledger are computed by hand from tokens.
* 2026-11-30: the model can differ per pass (`[llm.passes.*]`), so the price must be per model.

# Approach
1. Amend ADR 0015 (or a new ADR superseding its price point) and `specs/run-estimate.md`, `specs/token-accounting.md`.
2. Candidates for the prices, to choose at the plan (can be combined):
   1. a table shipped with the binary for the default models, dated, overridable per model in `retrodoc.toml`;
   2. the prices the provider publishes (to check: a models endpoint of OpenRouter that gives the price per token;
      DeepSeek has no such endpoint known), read once and cached;
   3. the cost the provider reports per call, when it does (to check), for the recap.
3. A model with no known price shows tokens only and says so; a local `base_url` costs zero.

# Specs
* `specs/run-estimate.md`: amends the "no price" of its intent and adds the amount to EST-1.
* `specs/token-accounting.md`: the amount in the recap.

# Milestone
A public beta

# Resources
* `docs/adr/0015-token-accounting-kept-apart-from-the-docs.md`, `docs/adr/0056-the-human-corrections-reach-the-passes-as-input-of-the-command.md`.
* `crates/retrodoc-pipeline/src/estimate.rs`, `crates/retrodoc-pipeline/src/usage_log.rs`, `docs/crates/pipeline.md`.

# Hints
* Cache hits are priced lower by some providers; say whether the amount counts them or is an upper bound.
* The rendered docs must not change with the prices (ADR 0010, no-op rerun).
