---
id: SET
status: accepted
adrs: [0019, 0020, 0021, 0027, 0028, 0034, 0035]
---

# Defaults of the pipeline settings

## Intent

The `[llm]`, `[pipeline]` and `[brief]` sections of `retrodoc.toml` choose the model and turn passes and readings on
or off. The user who runs `init` then `generate` must get the settings the measures settled, for the key they hold,
and a setting kept as an option must do what its key says.

## Requirements

### Behaviour

- **SET-10** (deterministic) `init` must write the recommended model of the provider the user names with
  `--provider` (`openrouter`, the default, or `deepseek`; table below), with the provider and the variable of its key,
  and print the name of that variable.
- **SET-13** (deterministic) `init` must write, under `[llm]`, the `reasoning_effort` of the provider it names
  (table of SET-12), and no `reasoning_effort` line for a provider whose cell is empty.
- **SET-2** (deterministic) The `retrodoc.toml` that `init` writes must read back as the default settings of its
  provider, the rules pass on.
- **SET-7** (deterministic) A `generate` on the `surface` path must warn when its surface holds no entity and no
  entry point while the repository has source files: the run documents no domain and lists its files as
  technical support.

### Contract

- **SET-1** (deterministic) A `retrodoc.toml` with no `rules` key in `[pipeline]` must read the rules pass as on;
  `rules = false` must read it as off.
- **SET-3** (deterministic) A `retrodoc.toml` with no `business_read` key must read the joint reading of the
  business files as on; `business_read = false` must read it as off.
- **SET-4** (deterministic) A `retrodoc.toml` that still names a removed key (`[pipeline] body_lines`) must fail to
  load with an error that names the key, says it was removed and tells to delete the line.
- **SET-5** (deterministic) A `retrodoc.toml` with no `evidence` key in `[brief]` must read the extracts of the
  signals closest to each feature and use case as on; `evidence = false` must read them as off.
- **SET-6** (deterministic) A `retrodoc.toml` with no `domains_from` key in `[pipeline]` must read the domains
  and features as built from the surface (`surface`); `domains_from = "contexts"` must read as that path.
- **SET-8** (deterministic) A `retrodoc.toml` must fail to load when it still names a setting of the removed
  `files` path (`domains_from = "files"` in `[pipeline]`, `batch_chars` in `[llm]`, a `[llm.passes.repo-map]`
  section), with no run of another path, and an error that names the setting, says it was removed (ADR 0035)
  and tells what to change.
- **SET-9** (deterministic) `generate` must open the LLM settings of the passes it calls only: those of the path it
  takes (`[pipeline] domains_from`) minus those the run turns off (`[pipeline] rules = false`, `--no-confidence`,
  `[pipeline] reconcile = false` or no project docs to reconcile with): settings of a pass it doesn't call that
  can't be opened (an API key missing) must not stop it.
- **SET-11** (deterministic) `init --provider` must refuse a provider other than `openrouter` and `deepseek`,
  naming both, and write no `retrodoc.toml`.
- **SET-12** (deterministic) A `retrodoc.toml` with no `model` key in `[llm]`, or a blank one, must read the
  recommended model of its `provider` (table below), with its recommended `reasoning_effort` when it names none (an
  effort that goes with that model only, not to a pass that resolves a model of its own); a
  `[llm.passes.<name>]` with no model or a blank one that sets another `provider` and asks that provider's own
  endpoint (no `base_url` left to it) the recommended model of that provider, with its recommended effort when
  neither the pass nor `[llm]` names one, else the model of `[llm]`.

  | provider | model written by `init` | `reasoning_effort` written by `init` | key variable |
  |---|---|---|---|
  | `openrouter` | `deepseek/deepseek-v4.1-flash` | | `OPENROUTER_API_KEY` |
  | `deepseek` | `deepseek-flash` | `none` | `DEEPSEEK_API_KEY` |

- **SET-14** (deterministic) A `[llm.passes.<name>]` with no `api_key_env` must read the key from the
  `api_key_env` of `[llm]` while it calls the endpoint of `[llm]` (same `provider`, or the `base_url` of `[llm]`
  kept) or a `base_url` of its own with the same `provider`, and from the key variable of its provider (table of
  SET-12) when it calls another provider's own endpoint or a `base_url` of its own with another `provider`.

## Scenarios

- **SET-H1** (happy; SET-10, SET-2) Given a tester holding a DeepSeek key, when they run `init --provider deepseek` then `generate` with
  `DEEPSEEK_API_KEY` set, then the run calls the DeepSeek API with its recommended model, no line of `retrodoc.toml`
  edited.
- **SET-H2** (happy; SET-10, SET-2) Given a tester holding an OpenRouter key, when they run `init` then `generate` with `OPENROUTER_API_KEY`
  set, then the run calls OpenRouter with its recommended model.
- (SET-1) Given a `retrodoc.toml` written before this change with `rules = false` in it, when it is read, then
  the rules pass stays off.
- (SET-4) Given `body_lines = 5` under `[pipeline]`, when any command loads the config, then it stops with
  `[pipeline] body_lines was removed` and the advice to delete the line, not a bare unknown-field error.
- (SET-3) Given a small library where the joint reading finds fewer entry points, when the user sets
  `business_read = false`, then each pass reads the business files on its own.

- (SET-5) Given a `retrodoc.toml` that `init` wrote before this change, with `evidence = false` in it, when it is
  read, then the extracts stay off: the change only reaches new and hand-written configs.
- (SET-6) Given a `retrodoc.toml` that `init` wrote before the key existed (2026-10-09), with no `domains_from`
  line, when it is read, then `generate` builds the domains from the surface.
- (SET-7) Given a repository in a language the surface passes don't read, when `generate` runs with the default
  config, then the log warns that no domain is documented and that the files are listed as technical support.
- (SET-8) Given a `retrodoc.toml` that `init` wrote between 2026-10-09 and 2026-10-28, with
  `domains_from = "files"` in it, when any command loads the config, then it stops with `domains_from = "files"
  was removed` and the advice to delete the line or set `surface`, not a bare unknown-variant error.
- (SET-9) Given the `surface` path and a `[llm.passes.contexts]` naming an API key variable that is not set, when
  `generate` runs, then it goes through its passes as if the section were not there.
- (SET-9) Given `rules = false` under `[pipeline]` and a `[llm.passes.rules]` naming an API key variable that is not
  set, when `generate` runs, then it goes through its passes as if the section were not there; the same for the
  confidence pass with `--no-confidence`.
- (SET-9) Given a `[llm.passes.reconcile]` naming an API key variable that is not set, when `generate` runs on a
  repository with no project docs, or with `reconcile = false` under `[pipeline]`, then it goes through its passes;
  on a repository with project docs and the pass on, it stops before any call, naming the `reconcile` pass.

- (SET-13) Given `init --provider deepseek`, then `[llm]` holds the `reasoning_effort` of the table; given `init`
  (OpenRouter), then it holds no `reasoning_effort` line and the server's default applies.
- (SET-12) Given a `retrodoc.toml` that `init` wrote before this change, with `model = "deepseek-chat"` and no
  `reasoning_effort`, when it is read, then both stay: the alias answers as long as the API keeps it.
- (SET-11) Given `init --provider anthropic`, then it stops naming `openrouter` and `deepseek` and writes no file.
- (SET-12) Given a `retrodoc.toml` with `provider = "deepseek"` and no `model` line, when it is read, then the model
  is the recommended DeepSeek one, not an OpenRouter id the DeepSeek API would refuse, with `reasoning_effort =
  "none"`: the model with no effort would think and double its completion tokens.
- (SET-12) Given `[llm]` on a local `base_url` with its own model and a `[llm.passes.brief]` that sets only
  `provider = "deepseek"`, when the brief pass runs, then it asks the local server the model of `[llm]`.
- (SET-14) Given `[llm]` with `provider = "deepseek"` and `api_key_env = "MY_DS_KEY"`, and a `[llm.passes.roles]`
  that sets only `provider = "deepseek"`, when the roles pass runs with only `MY_DS_KEY` set, then it reads
  `MY_DS_KEY`, not `DEEPSEEK_API_KEY`; with `provider = "openrouter"` in that pass, it reads `OPENROUTER_API_KEY`.
- (SET-14) Given `[llm]` on a local `base_url` with `api_key_env = "LOCAL_KEY"`, when a pass sets `base_url = ""`,
  then it reads the key variable of its provider; when a pass sets only another `provider`, it stays on the local
  server (SET-12) and reads `LOCAL_KEY`.
- (SET-14) Given `[llm]` with `provider = "deepseek"` and `api_key_env = "MY_DS_KEY"`, when a pass sets
  `provider = "openrouter"` and the OpenRouter URL as its `base_url`, then it reads `OPENROUTER_API_KEY`: the
  DeepSeek key never goes to OpenRouter.
- (SET-12) Given a `retrodoc.toml` that `init` wrote before this change, with `model = "anthropic/claude-sonnet-4.5"`
  in it, when it is read, then that model stays: the change only reaches new configs and configs with no `model`.

## Non-goals

- Choosing the provider from the API keys found in the environment: `init` writes what `--provider` names.
- A model per pass in the written `retrodoc.toml`: one model for every pass until a split is measured
  (`issues/done/measure_model_split_per_pass.md` was abandoned).
- Reading the recommended `reasoning_effort` when `retrodoc.toml` names a model but no effort: unset sends nothing,
  the server's default applies, as for any model set by hand.
- The effort through OpenRouter: its routing of `deepseek/deepseek-v4.1-flash` is not measured
  (`docs/findings.md`, section 19).
- Other providers than OpenRouter and DeepSeek (v1 scope, `PRODUCT.md`); a local server stays a `base_url` set by hand.
- `contexts` as the default: it needs the `contexts` map first and documents a slice per run, an opt-in for large applications (ADR 0034).
- Building the domains from the file summaries when the surface is empty: rejected by ADR 0035.
- The quality benchmark does not judge the rules: it always turns the rules pass off (`pass_replay rules` measures them).
- Reading only the start of method bodies: the measure kept the files whole (`issues/done/settle_experimental_settings.md`).
