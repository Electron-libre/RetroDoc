---
priority: high
depends_on: [prebuilt_binaries]
why: 'the first run of a tester is the beta; a failure there ends the trial before any feedback'
---
# Make the first run work on a machine that never saw the repository

# Goal
Every run so far was made on the author's machine, with the `.env` of the repository, the saved caches and the local
setup. Expected: on a clean machine, a released binary goes from `init` to `generate` to `ui` on a public
application by following the README alone, and every mistake a newcomer makes (no key, a wrong key, a key of the
other provider, no credit left, a path that is not a Git repository) ends with a message that says what to do.

# Approach
1. Measure first: on a clean user account or container, follow the README with the released binary and note each
   friction and each unclear message.
2. Fix the messages and the README; the cases of an API error come from what the providers return (`retrodoc-llm`).
3. Check the case of a macOS machine if one is available, or say it is not checked.

# Milestone
A public beta

# Resources
* `README.md`, `docs/tutorial.md`, `crates/retrodoc-cli/src/commands/init.rs`, `docs/crates/llm.md`.

# Hints
* Use a throwaway key or the cheapest model for the end of the path; the user's go before any paid call.
* Scratch copies under `$TMPDIR`, never the saved runs.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
A newcomer's mistakes on a first run (no key, key refused, key of the other provider, no credit, not a Git
repository) end on a message that says what to do, and stop the run instead of degrading a pass (spec FRE). Out of
scope: the released binary and `install.sh` (no release published yet, the raw URL of `install.sh` answers 404: the
tag push is the user's), the default model (`default_model_for_the_beta`), macOS (no machine: said not checked).
Measure: a release build in a clean environment (`env -i`, empty `HOME`, outside the repository, so no `.env`) on a
fresh clone of linkding, with fake keys only (free 401s), no paid call.

## Measure (2026-11-30, 95ab97a, release build, clean env)
| Case | What the newcomer sees |
|---|---|
| no key | the whole estimate table, then `LLM settings of the sources pass` / `could not initialize the LLM provider (missing API key?)` / `environment variable OPENROUTER_API_KEY is not set`: no word on how to set it |
| `provider = "deepseek"`, only `OPENROUTER_API_KEY` set | same, `DEEPSEEK_API_KEY is not set`, no hint at the key that is there |
| fake key on OpenRouter | a WARN that the sources pass goes on with a guess, then `failed to write the product brief` and the raw `HTTP status 401 Unauthorized: {"error":{"message":"User not found."...}}` three times |
| OpenRouter key (`sk-or-`) on DeepSeek | same, DeepSeek's raw JSON (`Authentication Fails ... ****0000 is invalid`), no hint at the provider |
| no credit (402) | not reproduced (no empty account); OpenRouter and DeepSeek answer 402, not retried, raised as the raw JSON, no word on the resume |
| directory with no `.git` | `init` writes `retrodoc.toml` and says to set the key; `scan`/`generate` fail with libgit2's `could not find repository ... class=Repository (6); code=NotFound (-3)` |
| `report` / `ui` before `generate` | clear (`run retrodoc generate first`) |
| `install.sh` | 404: no release published yet |

## Plan
1. [x] LLM errors of the key and the credit: `retrodoc-llm` reads 401 as a refused key and 402 as no credit (own
   `LlmError` variants, not retried), the missing-key message says how to set it and names the other provider's
   variable when set, a refused `sk-or-` key names `provider = "openrouter"`, the key never printed; verified by tests
   against a local fake server and the binary with no key; makes true FRE-1, FRE-2, FRE-3, FRE-5, FRE-6, FRE-7, FRE-9
   (~350 lines). (autonomous)
2. [x] The passes that go on without an answer (sources, business files, roles of the unmatched files,
   reconciliation) stop on a refused key or no credit; verified by `generate` through the binary on a fake server
   answering 401 then 402 mid-run, the rerun resuming; makes true FRE-10 (~200 lines). (autonomous)
3. [x] Not a Git repository: `init`, `scan`, `generate` refuse a directory that is not the root of a repository, name
   the root when it is inside one, `init` writes nothing; verified by tests through the binary; makes true FRE-4,
   FRE-8, FRE-11, spec FRE `accepted` (~150 lines). (autonomous)
4. [x] Docs: the dated measure in `docs/findings.md`, a "When the first run fails" section in the README and the
   tutorial (the messages and what to do), the known limit on macOS kept; verified by `update-docs` and a reread
   (~100 lines). (autonomous)

5. [x] Fixes of the `high` review of the issue; verified by tests through the binary (FRE-1, FRE-4, FRE-5, FRE-8). (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 95ab97a42dbbb781681384b1008f58f2d6281ed9
- `--path` on a subfolder of a repository is refused with the root named (FRE-8), not resolved to the root.
- The released binary stays not verified: the issue closes on this measure, marked so.
- Spec: `specs/first-run-errors.md` (FRE), new.

## Deliverable 1: errors of the key and the credit
- done: `LlmError::KeyRefused` (401) and `NoCredit` (402) name the provider or the `base_url` server, the variable of
  the key and the provider's `error.message`, never the key; a 401 on the provider's own endpoint says when the key has
  the other provider's shape; `MissingApiKey` says how to set the key and names the other provider's variable when set.
- checks: `cardinal run project-check` green; `docs/crates/llm.md` updated.
- red: FRE-H1, FRE-1, FRE-2, FRE-3, FRE-5, FRE-6, FRE-7, FRE-9: `no variant named KeyRefused found for enum LlmError`;
  through the binary, `"export OPENROUTER_API_KEY=" missing from` the message of a missing key.
- not verified: a real 402 of OpenRouter or DeepSeek (no empty account); the shape of their 402 body is taken from
  their docs (`error.message`), and any other body is quoted as is.
- Code review: no findings.

## Deliverable 2: a refused key or no credit stops the run
- done: the sources of the brief, the business files, the roles of the unmatched files and the reconciliation return
  a refused key or no credit (`PipelineError::refuses_every_call`) instead of a warning; the reconciliation saves the
  verdicts given first.
- checks: `cardinal run project-check` green; `docs/crates/pipeline.md` updated.
- red: FRE-H2, FRE-2, FRE-3, FRE-10: `sources: the run went on` with a 401 on the sources pass; `the run went on`
  with a 402 on the business files.
- not verified: nothing beyond deliverable 1.
- Code review: no findings.

## Deliverable 3: not a Git repository
- done: `retrodoc_ingest::check_repository` refuses a directory that is not the root of a Git repository, naming the
  root of the one it is inside; `init` calls it before writing, `Workspace` before ingesting and when no
  `retrodoc.toml` is found (so `scan` on a subfolder names the root rather than asking for `init`); spec FRE
  `accepted`. Two older tests whose "repository" had no `.git` (`a_repo_without_config_asks_for_init`, WEB-9) now
  `git init` it.
- checks: `cardinal run project-check` green; `docs/crates/core-ingest.md` updated.
- red: FRE-4, FRE-8, FRE-11: `["init"] did not fail` on a directory with no `.git` and on `app/` of a repository;
  `scan` printed libgit2's `class=Repository` error.
- not verified: a bare repository, or `--path` on the `.git` directory itself (not a first-run case).
- Code review: no findings.

## Deliverable 4: docs
- done: `docs/findings.md` §18 (the measure, before and after), a table "When the first run stops" in the README's
  Quick start, a note in tutorial §2; the known limit on macOS kept as it is.
- checks: `cardinal run project-check` green; the messages quoted re-measured with the new binary in the clean
  environment (fake keys, no paid call).
- red: none (docs).
- not verified: the released binary, `install.sh` and macOS, as decided.
- follow-up noted in §18: a pipeline error of the LLM prints the provider's message twice (its line and its cause),
  as before this issue.
- Code review: no findings.

## Deliverable 5: fixes of the high review
- `high` review of the issue: 8 findings, all fixed:
  - a repository libgit2 refuses for another reason (owner check, corrupt) gave "not a repository": only `NotFound`
    is, the rest is libgit2's error;
  - a custom `api_key_env` unset with the configured provider's own default set suggested that same provider: the
    configured provider is never suggested;
  - an empty key variable was sent and refused: it is a missing key;
  - the reconciliation saved its kept verdicts on a refusal, which could drop verdicts of another model: no save,
    each batch judged is already saved;
  - a `.git` directory or a bare repository passed the check: the working tree must be the directory;
  - the 402 message said "it resumes" in `ask`/`chat`: "(`generate` resumes where it stopped)";
  - the missing-key message said `api_key_env` names the variable, false for DeepSeek's default: "names another
    variable";
  - the `# Errors` of `infer_sources`, `infer_business_files` and `judge` name the refusal.
- checks: `cardinal run project-check` green; spec FRE scenarios added (no new requirement); `docs/crates/llm.md`,
  `docs/crates/core-ingest.md` updated.
- red: FRE-1, FRE-4, FRE-5, FRE-8: `["init"] did not fail` on `.git`; an empty key and a custom unset key reached the
  estimate and a call instead of the missing-key message.
- not verified: the owner check of libgit2 (needs a repository owned by another user); no test for it.
- Code review: 1 finding: the reconciliation would lose the verdicts judged before a refusal without its save; not
  changed: the loop saves `kept` after each batch (`judge.rs`, end of the loop body), so nothing judged is lost.
