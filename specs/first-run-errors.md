---
id: FRE
status: accepted
adrs: [0024]
---

# Errors of a first run

## Intent

Turn each mistake a newcomer makes on a first run (no API key, a key refused, a key of the other provider, an account
with no credit left, a path that is not a Git repository) into a message that says what to do, so a trial does not end
on a raw HTTP or Git error.

## Requirements

### Behaviour

- **FRE-1** (deterministic) A command that calls the LLM, run with the variable of its API key unset, must stop
  before its first LLM call with a message that names the variable, says how to set it (`export` or a line of a
  `.env` file) and names `api_key_env` of `retrodoc.toml`.
- **FRE-2** (deterministic) A key the provider refuses (HTTP 401) must stop the run at the first refusal with a
  message that names the variable of the key and the provider, quotes the provider's message and asks to check the
  key and the `provider` of `retrodoc.toml`.
- **FRE-3** (deterministic) An account with no credit left (HTTP 402) must stop the run with a message that says so,
  quotes the provider's message and says that the same command, run again once credit is added, resumes where the
  run stopped.
- **FRE-4** (deterministic) `init`, `scan` and `generate` on a directory that is not the root of a Git repository
  must stop with a message that names the directory and says that RetroDoc reads the history of a Git repository.

### Contract

- **FRE-5** (deterministic) When the variable of the key is unset and the default variable of the other provider
  (`OPENROUTER_API_KEY`, `DEEPSEEK_API_KEY`) is set, the message of FRE-1 must name that variable and the `provider`,
  `api_key_env` and `model` values that read it (the recommended model of that provider, `specs/pipeline-settings.md`
  SET-12), and its `reasoning_effort` when that provider has one (SET-13).
- **FRE-6** (deterministic) When a refused key has the shape of the other provider's key (an OpenRouter key starts
  with `sk-or-`) and no `base_url` is set, the message of FRE-2 must say that it looks like a key of the other provider
  and name the `provider`, `api_key_env` and `model` values that take it, and its `reasoning_effort` when that
  provider has one (`specs/pipeline-settings.md` SET-13).
- **FRE-7** (deterministic) A request refused for its key or for the credit of the account must not be sent again.
- **FRE-8** (deterministic) When the directory of FRE-4 is inside a Git repository, the message must name the root of
  that repository as the `--path` to give.
- **FRE-9** (deterministic) No message of this spec must print the value of the key.
- **FRE-10** (deterministic) A refused key or an account with no credit must stop the passes that otherwise go on
  without an answer (the sources of the brief, the business files, the roles of the unmatched files, the
  reconciliation with the existing docs) instead of a warning.
- **FRE-11** (deterministic) `init` on the directory of FRE-4 must not write `retrodoc.toml`.

## Scenarios

- **FRE-H1** (happy; FRE-1) Given a fresh `retrodoc.toml` and no key in the environment, when the newcomer runs
  `retrodoc generate`, then it stops with the name of the variable and how to set it; once it is exported, the same
  command runs.
- **FRE-H2** (happy; FRE-3, FRE-10) Given a run that has written some passes, when the account runs out of credit, then
  the run stops with the message of FRE-3; once credit is added, the same command resumes from the passes not done.
- (FRE-5) Given `provider = "deepseek"`, `DEEPSEEK_API_KEY` unset and `OPENROUTER_API_KEY` set, then the message names
  `OPENROUTER_API_KEY` and `provider = "openrouter"`, `api_key_env = "OPENROUTER_API_KEY"` and
  `model = "deepseek/deepseek-v4.1-flash"`: the three lines `init --provider deepseek` wrote for the other provider.
- (FRE-1) Given the variable of the key set to an empty value (`OPENROUTER_API_KEY=` in a `.env`), then it is a
  missing key, not a key sent and refused.
- (FRE-5) Given `provider = "openrouter"`, a custom `api_key_env` unset and `OPENROUTER_API_KEY` set, then the message
  names no `provider` value: the provider is already the one that reads it.
- (FRE-6) Given `provider = "deepseek"` and a key that starts with `sk-or-`, when DeepSeek answers 401, then the
  message says the key looks like an OpenRouter key and names `provider = "openrouter"`.
- (FRE-6) Given a `base_url` (a local server) answering 401, then the message of FRE-2 holds no guess on the provider.
- (FRE-10) Given the first call of `generate` (the sources of the brief) answered 401, then the run stops there, with
  no warning that it goes on with a guess.
- (FRE-2) Given an answer 403 or 400, then the error stays the generic one of the provider: only 401 is read as a
  refused key.
- (FRE-4, FRE-8) Given `--path` on the `app/` folder of a repository, then the message names the root of the
  repository as the path to give.
- (FRE-4, FRE-8) Given `--path` on the `.git` directory of a repository, then it is refused with the root named.
- (FRE-4) Given a repository libgit2 refuses to open for another reason (owned by another user, corrupt), then the
  error is libgit2's, not "not the root of a Git repository".
- (FRE-4, FRE-11) Given `init` on a directory with no `.git`, then it stops and writes no `retrodoc.toml`.
- (FRE-4) Given `--path` on a directory that does not exist, then the message says the path was not found.

## Non-goals

- Checking the key with a call before the run: the first call of the run is the check.
- Telling a refused key from an expired or revoked one: the provider's message, quoted, says it.
- The messages of a server set through `base_url` beyond the HTTP status: each local server words its own errors.
- A machine other than Linux: the macOS binary is not tried by this spec.
