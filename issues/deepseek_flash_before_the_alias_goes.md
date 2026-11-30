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
