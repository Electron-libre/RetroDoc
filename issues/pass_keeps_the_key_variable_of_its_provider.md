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
