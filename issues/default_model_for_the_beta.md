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
