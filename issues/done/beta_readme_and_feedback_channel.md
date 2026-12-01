---
priority: high
depends_on: [beta_on_other_stacks, prebuilt_binaries, export_the_reviews_as_feedback]
why: 'the README is the only guide of a tester and the channel is where the feedback lands; the beta opens with them'
---
# Write the README of the beta and open a feedback channel

# Goal
The README says "Status: v1 (MVP)", installs from source, gives no typical token volume or duration, and does not say that the
code of the application is sent to the LLM provider. The GitHub repository has issues but no template and no
discussions. Expected: a README of the beta (status, install, supported stacks, typical token volume and duration, known
limits, what leaves the machine), issue templates for a bug, docs found wrong and docs found useless, discussions
open, and the way to attach the feedback file.

# Findings
* 2026-11-30: `gh repo view`: public, issues on, discussions off; no `.github/ISSUE_TEMPLATE`.
* 2026-11-30: the README names OpenRouter and DeepSeek and the local `base_url`, but not what is sent to them.

# Approach
1. "What leaves your machine": the files and history excerpts sent per pass, to which provider, and the local
   `base_url` as the alternative.
2. The supported stacks and token volumes from `beta_on_other_stacks`, the tokens left to convert by the tester at the
   prices of their plan; the install from `prebuilt_binaries`; the feedback file from
   `export_the_reviews_as_feedback`.
3. The issue templates and the discussions (a repository setting the user changes).

# Milestone
A public beta

# Resources
* `README.md`, `PRODUCT.md` (Scope of v1, Risks), `docs/tutorial.md`, skill `update-docs`.

# Hints
* Name no private application; the figures of a large private one are given generically.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
The README becomes the guide of a beta tester: status, install, supported stacks, a typical run in calls, tokens and
minutes, known limits, what is sent to the LLM provider, and how to give feedback (with `retrodoc feedback`). GitHub
gets issue forms (bug, docs found wrong, docs found useless) and discussions. Out of scope: any code change; the
figures of `token_cap` and `default_model_for_the_beta`, which update the README when they land.

## Plan
1. [x] README of the beta: the status block, "Supported stacks" (the table of `docs/findings.md` §17), "A typical
   run" (95 to 700 source files: 95 to 453 calls, 0.3M to 2.3M tokens in, 27k to 172k out, 2 to 11 min with
   `deepseek-chat` at concurrency 4; a large application through `domains_from = "contexts"`; tokens to convert at
   the prices of the tester's plan), "Known limits", "What leaves your machine" (per pass: the file tree, manifests,
   code excerpts, commit messages, doc sections and test names, to the provider of `[llm]` or of a pass, the docs
   and cited code for `ask`/`chat`/`ui --ask`; a local `base_url` as the alternative; no telemetry) and "Give
   feedback"; `PRODUCT.md` line on data aligned; verified by rereading against the code (`--help`, the passes of
   `docs/crates/pipeline.md`) and `just check`. (autonomous)
2. [x] Issue forms and the channel: `.github/ISSUE_TEMPLATE/{bug.yml,docs-wrong.yml,docs-useless.yml,config.yml}`
   (each asks for the version, the stack, the model, and the `feedback.json` attached; `config.yml` points
   questions to the discussions); verified by a YAML parse of each form and `just check`; the rendering on GitHub
   checked once the branch is pushed (by the user). (autonomous)
3. [x] Fixes of the `high` review of the whole issue (`Code review high: 6 findings`); verified by the `low` review
   and `just check`. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 1cb31569ab81f107dece6f45dbda07e2bbc44925
- Discussions (1 a): the user enables them with `gh repo edit --enable-discussions` when pushing the branch.
- Issue forms in YAML (2 a).
- No figure of a large private application (3 a): the `contexts` mode is described without one.

## Deliverable 1 summary
- done: README of the beta (status, what leaves your machine, supported stacks, a typical run, known limits, give
  feedback); `docs/tutorial.md` links to the data and feedback sections; `PRODUCT.md` already says no data leaves
  but the prompts (n/a).
- red: none (docs only, no test).
- Code review: no findings
- not verified: the anchors resolve only once rendered on GitHub; the claims were checked against the code (the only
  HTTP client is `retrodoc-llm`, htmx embedded, commit authors never in a prompt) and `docs/findings.md` §17.
- decisions needed: none.

## Deliverable 2 summary
- done: `.github/ISSUE_TEMPLATE/`: forms `bug.yml`, `docs-wrong.yml`, `docs-useless.yml` (each asks for the version,
  the stack with no private name, the provider and model, and the `feedback.json` dropped in), `config.yml` (blank
  issues off, questions sent to the discussions).
- red: none (configuration, no test); each form parsed as YAML with the field types GitHub accepts.
- Code review: no findings
- not verified: the rendering on GitHub (after the push); the labels `docs-wrong` and `docs-useless` do not exist on
  the repository yet, GitHub leaves them off until they are created; the discussions stay closed until the user
  enables them (decision 1 a).
- decisions needed: none.

## Deliverable 3 summary
- done: README "What leaves your machine": `benchmark --judge` sends the docs and the reference, `surface`,
  `benchmark` and `benchmark-table` send nothing, the authorization files named among the files read, `ui` listens
  on `127.0.0.1` unless `--bind`, a remote image of the project's docs is fetched by the browser; the forms set a
  title prefix (`[bug]`, `[docs wrong]`, `[docs useless]`) so the kinds stay apart without labels.
- red: none (docs and configuration).
- Code review high: 6 findings: 4 fixed in the README and the forms; the remote images of `retrodoc ui` filed as
  `issues/done/remote_images_in_the_web_ui.md` (medium, milestone "A public beta"), the README stating them meanwhile;
  the discussions and the labels `docs-wrong` and `docs-useless` are repository settings the user makes at the push
  (decision 1 a): `gh repo edit --enable-discussions`, `gh label create docs-wrong`, `gh label create docs-useless`.
- Code review: no findings
- not verified: the rendering of the forms on GitHub, until the push.
- decisions needed: none.
