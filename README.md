<p align="center"><img src="docs/logo/retrodoc-wordmark.svg" alt="RetroDoc, catch up on your documentation debt" width="480"></p>

# RetroDoc

Catch up on a software project's documentation debt with LLM agents.

RetroDoc reads a local Git repository (code, commit history, existing Markdown docs) and writes the
**functional documentation** nobody wrote: domains, features, use cases, steps and actors, each with a
Mermaid sequence diagram and a confidence score. It also tells you where the documentation debt is.

> **Status: public beta.** Functional documentation only, local Git repos only, [OpenRouter](https://openrouter.ai)
> or the [DeepSeek](https://platform.deepseek.com) API as the LLM provider (any OpenAI-compatible endpoint, such as a
> local Ollama, works through `base_url`), with your own key: RetroDoc gives the tokens of a run, you convert them at
> the prices of your plan. Before a first run, read [what leaves your machine](#what-leaves-your-machine), the
> [supported stacks](#supported-stacks), [a typical run](#a-typical-run) and the [known limits](#known-limits); your
> reviews of the generated docs are the [feedback](#give-feedback) the beta is for.
> Technical/C4 docs, GitHub/GitLab/Jira connectors and multi-provider support are future work, see
> [PRODUCT.md](./PRODUCT.md) for the vision and [ROADMAP.md](./ROADMAP.md) for the roadmap.

## What you get

```
docs/
  functional/
    llms.txt                             # index for agents: domains, features, confidence
    <domain>/
      README.md                          # domain overview, confidence
      <feature>.md                       # list of use cases
      use-cases/<feature>/<use-case>.md  # business narrative, steps, actors, diagram, confidence
  _retrodoc/
    coverage-report.md                   # gaps and low-confidence sections
    run-metadata.json                    # model, date, analyzed commit
    rendered-pages.json                  # hash of each page written, to remove the pages no run produces any more
```

- **Grounded**: use cases are built from the code that actually runs (routes, handlers, models), and each
  step cites it. A cross-check pass asks the LLM to verify every step against the cited code.
- **Business language**: the output describes what users do, not what the code does. A deterministic
  score flags use cases that read like a paraphrase of the code.
- **Safe to rerun**: unchanged units are not sent to the LLM again, an interrupted run resumes where it
  stopped, and rewriting identical docs is a no-op. `--dry-run` previews a diff before anything is written.

## Install

On Linux (x86_64, aarch64) and macOS (Apple silicon), install the binary of the latest release, checked against its
SHA-256, into `~/.local/bin`:

```sh
curl -fsSL https://raw.githubusercontent.com/Electron-libre/RetroDoc/main/install.sh | sh
```

`RETRODOC_VERSION=v0.15.0` installs another release, `RETRODOC_INSTALL_DIR=<dir>` another directory; the archives
and their checksums are on the [releases page](https://github.com/Electron-libre/RetroDoc/releases).

On another platform, or to work on RetroDoc, build it from source: it is a Rust workspace; the toolchain is pinned in
`rust-toolchain.toml` (rustup installs it on first build), bump it deliberately.

```sh
git clone https://github.com/Electron-libre/RetroDoc && cd RetroDoc
cargo build --release          # binary: target/release/retrodoc
```

## What leaves your machine

RetroDoc has no server of its own and sends no telemetry. Its only network calls are the LLM requests, to the endpoint
of `[llm]` in `retrodoc.toml` or of a `[llm.passes.<name>]`: OpenRouter (which forwards them to the provider of the
model), the DeepSeek API, or the `base_url` you set. With a `base_url` on your machine (Ollama, llama.cpp), nothing
leaves it.

What the requests hold is **your application's code and history**, in pieces:

| Command | Sent to the LLM |
|---|---|
| `generate` (and the single-stage commands `brief`, `roles`, `glossary`…) | the file tree and the manifests; samples of the existing Markdown docs, commit subjects, the schema, translations and test names; the source code of the files the passes read (the entry point files, the files they reach, the business files, the authorization files), in numbered excerpts; the sections of the existing docs set against the generated items. Not the commit diffs nor their authors |
| `ask`, `chat`, `ui --ask` | your question, then what the agent reads through the read-only tools: the generated docs, the code and the history they cite, the reviews and edits made in `retrodoc ui` (with their author) |
| `benchmark --judge` | the generated docs and the hand-written reference they are scored against |
| `init`, `scan`, `surface`, `render`, `report`, `search`, `mcp`, `ui`, `feedback`, `benchmark` (without `--judge`), `benchmark-table` | nothing: no LLM call |

The web interface of `retrodoc ui` listens on `127.0.0.1` unless `--bind` says otherwise, and serves its own script and
styles; an image that the project's own docs link by URL (a CI badge) is shown as a link you open on purpose, never
fetched by the browser, and every page tells the browser, by its Content-Security-Policy, to load nothing from
elsewhere. The generated docs, the
caches and the reviews stay in the analyzed repository (`docs/`, `.retrodoc/`). `retrodoc feedback` writes a file and
sends nothing; you choose to attach it.

## Quick start

```sh
export OPENROUTER_API_KEY=...     # or DEEPSEEK_API_KEY with --provider deepseek below; a .env file works too

retrodoc init     --path <target-repo>   # creates retrodoc.toml (--provider deepseek for a DeepSeek key)
retrodoc scan     --path <target-repo>   # files + history + existing docs, no LLM, nothing written
retrodoc generate --path <target-repo> --dry-run   # run the pipeline, preview the diff
retrodoc generate --path <target-repo>             # write the docs
retrodoc report   --path <target-repo>   # documentation debt report, no LLM
```

During development, replace `retrodoc` with `cargo run -p retrodoc-cli --`.

**When the first run stops**, the message says what to do:

| Message | What to do |
|---|---|
| `environment variable … is not set` | export the key, or put it in a `.env` file of the directory you run `retrodoc` from; with `provider = "deepseek"`, the variable is `DEEPSEEK_API_KEY` |
| `… refused the API key in …` | check the key, and that `provider` matches it: an OpenRouter key starts with `sk-or-` |
| `… has no credit left …` | add credit, then run the same command again: it resumes where it stopped |
| `… is not the root of a Git repository` | give `--path` the root of a clone (the message names it when the path is inside one) |

New to RetroDoc? The [tutorial](./docs/tutorial.md) walks through a first run, reading the docs and the debt
report, reviewing them in the web interface, questioning them and keeping them up to date. The
[review walkthrough](./docs/review-walkthrough.md) shows, capture by capture, a reader reviewing the generated docs
in `retrodoc ui`: from the debt to a section validated, marked wrong, corrected or settled with the agent.

![Correcting the narrative of a use case in retrodoc ui, with its live preview](docs/images/review-walkthrough/correct-the-text.gif)

### Commands

| Command | Purpose |
|---|---|
| `init` | Create a default `retrodoc.toml`, set for the provider of your key (`--provider openrouter`, the default, or `deepseek`) and its recommended model |
| `scan` | Summarize the repo (files, history, docs) without writing; the languages a saved `roles.yaml` names count as source |
| `generate` | Run the whole pipeline and write the docs (`--dry-run`, `--estimate`, `--force`, `--no-confidence`, `--confidence-sample N`, `--max-files N`, `--token-cap N`) |
| `render` | Write the docs from the cached artifacts of the last run, no LLM call; a section a human edited in `retrodoc ui` shows the edited text, marked with its author and date |
| `report` | Print the documentation debt report, with the sections a human marked wrong in `retrodoc ui`, no LLM call |
| `mcp` | Serve the generated docs to LLM agents (Claude Code, Cursor…) as a read-only MCP server over stdio, no LLM call; a domain, feature or use case gives its human review, says when the review is outdated (the section rewritten or its code changed since) and warns when it was marked wrong; an edited section says it is a human edit, and an outdated edit ends with the text the last run generated. Point the agent at `retrodoc mcp --path <repo>` |
| `ui` | Browse and search the generated docs in a local web interface (a home page that says where to start, a map of the domains, domains, confidence, stale code, the cited code and its history, the files no doc cites, the glossary, the business rules, the actors, the project's own docs, the debt of the docs to audit (with the code no doc covers and what the project's own docs contradict or leave out), ranked by a priority that crosses the weight of its kind and how weak each item is with the churn of its busiest file and its entry points and a dashboard of where it concentrates and how the figures moved across the runs), the history of the runs, with the sections a `generate` added, removed or made worse, and a form on each domain, feature and use case to mark it validated, wrong or to review (saved in `.retrodoc/reviews.json`; a section validated or marked wrong leaves the debt for its list "Fixed" until its section is rewritten or its code changes (an edit saved after the review keeps it there), one to review enters it, an outdated review is flagged, an edit whose section was rewritten or whose code changed since enters it and is flagged on its page with the new generated text, until each field is written again or the edit is confirmed in the form, and the dashboard shows the share reviewed), and a form to correct its name, description and narrative (the narrative previewed as it is typed; saved in `.retrodoc/edits.json`, shown over the generated text, which one button brings back after a confirmation, and marked edited in the lists), no LLM call: `retrodoc ui --path <repo> [--bind 127.0.0.1:8730]` prints the URL to open; with `--ask`, an ask page questions the docs like `chat`, each tool call of the agent shown as it runs, each answer with its sources linked to their pages and the calls and tokens of the question and of the conversation (LLM calls of the pass `ask`, the recap printed and saved at Ctrl-C) |
| `ask` | Answer a question about the application from the generated docs: the LLM reads them with the read-only tools of the MCP server (and the code and history they cite), then the answer is printed with the domains, features, use cases and files it rests on, each checked against what the tools showed, and warns of those with a low confidence or whose code changed since the docs were generated (`--max-rounds N`, 8 by default; settings in `[llm.passes.ask]`); writes only its usage. `retrodoc ask "Who can cancel an order?" --path <repo>` |
| `chat` | Ask questions one after the other, each answered like `ask` after the earlier questions and answers, so a follow-up need not restate its context; one question per line, `exit`, `quit` or the end of the input ends it (`--max-rounds N` per question; settings in `[llm.passes.ask]`); writes only its usage. `retrodoc chat --path <repo>` |
| `search` | Search the generated docs lexically, no LLM call (what the MCP server's `search_docs` finds) |
| `feedback` | Write the reviews made in `retrodoc ui` as anonymous feedback to attach to a report on RetroDoc (`.retrodoc/feedback.json`, printed): the verdicts per kind of section against their scores, the source files per extension and the tokens of the last `generate`, with no name, text or path of the application (`--output <file>`; `--comments` adds the comments of the reviews, which can name it), no LLM call, nothing sent |
| `brief` | Write the product brief (what the application does, for whom, its main objects and capabilities) from docs, commits, manifests, schema, translations and tests (`--force`, `--signals` to only count the evidence, no LLM call) |
| `roles`, `business-files`, `contexts`, `glossary`, `entry-points`, `actors`, `surface` | Run or inspect one early pipeline stage on its own |

Run `retrodoc <command> --help` for the details.

### Controlling cost on a large repo

Before its first LLM call, `generate` prints an estimate of the calls and tokens of each pass and in total, a range
extrapolated from runs measured on other applications (a rerun with nothing changed is estimated at zero, plus the
units a review `wrong` not yet answered asks again);
`generate --estimate` prints it and stops, with no LLM call and nothing written. Tokens only, no price. The recap
at the end of the run sets each pass against its range (within it, or the miss in percent), and `.retrodoc/cache/usage.json`
keeps both.
To bound a run: `--max-files N` keeps only the best-ranked files (the features still come from every
entry point; with `contexts` it is the reading budget of a run), `--no-confidence` / `--confidence-sample N` limit the
verification pass, and `llm.concurrency` parallelizes the use cases, the rules and the confidence checks.
To cap what a run spends, `--token-cap N` (or `token_cap` in `[llm]`; also on `ask`, `chat` and `ui --ask`) stops
the command before its tokens, as the servers report them, pass N: a `generate` whose estimate passes N even at its
low end does not start, and one stopped midway says the pass it stopped in and the passes left, and resumes there
on the next run; `chat` ends on the refusal, and `ui --ask` refuses each question asked after it on the page. A server that reports no token counts cannot be capped: the command stops at its first answer.

## Supported stacks

RetroDoc reads no framework convention: the LLM recognizes the stack from the file tree and the manifests. What
has been checked so far:

| Status | Stacks |
|---|---|
| **Supported**: a real application measured end to end | Ruby (Rails), Python (Django), TypeScript (Next.js), Java (Spring Boot), Go (`net/http`) |
| **Tried**: a minimal application through the whole pipeline, with a fake LLM | JavaScript (Express), TypeScript (NestJS), Python (Flask, FastAPI), Kotlin (Spring Boot, Ktor), C# (ASP.NET Core), PHP (Laravel, Symfony), Rust (Axum, Actix), Swift (Vapor), Scala (Play), Go (Gin) |
| **Parsed**, no framework checked | C, C++ |
| **Generic path only**: no parser, the run finishes, not measured | any other language |

A run on a tried or a generic stack is the feedback the beta needs most.

## A typical run

Measured on three public applications (TypeScript, Java and Go) with `deepseek-chat`, the alias of `deepseek-flash`
with the thinking off, at `concurrency = 4`, the
rules pass on, the repository's own docs read:

| Source files read | LLM calls | Tokens in | Tokens out | Duration |
|---|---|---|---|---|
| 95 to 700 | 95 to 453 | 0.3M to 2.3M | 27k to 172k | 2 to 11 minutes |

With the model `retrodoc init` writes for each provider, the same model under two names:

| `init --provider` | Model | Cost of those runs | Source |
|---|---|---|---|
| `deepseek` | `deepseek-flash`, `reasoning_effort = "none"` | $0.09 to $0.61 | measured under its alias `deepseek-chat`, the same request, prices of 2026-11-30, cached tokens counted |
| `openrouter` (default) | `deepseek/deepseek-v4.1-flash` | about $0.03 to $0.22 | not measured through OpenRouter: the tokens above at its listed prices of 2026-11-30, no cache counted |

Every benchmark and figure of this project ran on that model; another model is your choice in `retrodoc.toml`, at
a quality and a cost not measured. For another plan, multiply the tokens in and out by its prices (a share of the
tokens in is usually billed at the cached price). `generate --estimate` gives the range for your repository before any call, and
the recap at the end gives what the run used, per pass. A rerun with nothing changed makes no call; a rerun after a
change asks again only the units it touches. On a large application, `domains_from = "contexts"` documents it a
bounded context at a time, each run within `--max-files` (see [Configuration](#configuration)). A slower local model
takes longer: no full run of a benchmark application on a local model has finished yet.

## Known limits

- **The estimate can miss**: it is a range extrapolated from other applications, and misses most on the entry
  points of Go and TypeScript applications (up to 2.8 times the calls of its high end on that pass). Bound a run
  with `--token-cap N`, `--max-files`, `--no-confidence` or `--confidence-sample N`, or stop it with Ctrl-C: the
  next run resumes where it stopped. The cap counts the tokens the servers report: a call larger than every one
  before it can pass it by its excess.
- **Resources left `uncategorized`**: when neither the domains call nor the placement call that follows it place some resources, their features and use
  cases are generated, then left out of the Markdown pages, the web interface and the MCP answers; the debt report
  lists their files as undocumented code, and the coverage report may still name them.
- **A warning that the server refused the JSON schema** is expected with the DeepSeek API: the run goes on with plain
  JSON answers, and `llm.structured_output = false` silences it.
- **Only the author has run RetroDoc so far**, on Linux; the released binaries for macOS have not been tried on a
  clean machine.
- The generated docs are in English unless `[output] language` says otherwise; the confidence and business-language
  scores are computed by RetroDoc, not checked by a human who knows the application.

## Give feedback

What the beta needs to know is whether the generated docs are right and useful to someone who takes over the
application. To send it:

1. Review the docs in `retrodoc ui --path <repo>`: mark a domain, feature or use case validated, wrong or to review
   (the [tutorial](./docs/tutorial.md) shows how). A dozen sections are enough.
2. `retrodoc feedback --path <repo>` writes `.retrodoc/feedback.json`: the verdicts per kind of section against
   their scores, the source files per extension and the tokens of the last `generate`, with no name, text nor path of
   your application. Read it before you send it; `--comments` adds the comments of your reviews, which can name it.
3. [Open an issue](https://github.com/Electron-libre/RetroDoc/issues/new/choose) with the form that fits (a bug,
   docs found wrong, docs found useless) and drop `feedback.json` into it. Questions, impressions and the stacks you
   tried go to the [discussions](https://github.com/Electron-libre/RetroDoc/discussions).

## Configuration

`retrodoc init` writes a `retrodoc.toml` at the root of the analyzed repo, set for the provider of your key:
`--provider openrouter` (the default) or `--provider deepseek`, each with its recommended model (below):

```toml
# [project]
# name = "Shop"                     # the name the web interface shows; unset: the name of the repository's directory

[llm]
provider = "openrouter"             # or "deepseek" (init --provider deepseek)
api_key_env = "OPENROUTER_API_KEY"   # name of the variable, never the key itself (DEEPSEEK_API_KEY for deepseek)
model = "deepseek/deepseek-v4.1-flash"   # "deepseek-flash" for deepseek; unset: the recommended model of the provider
# base_url = "http://localhost:11434/v1/chat/completions"   # any OpenAI-compatible server
# reasoning_effort = "none"   # skip "thinking" on models that support it; init --provider deepseek writes it; unset: the server's default, the provider's recommended one when model is unset too
# temperature = 0             # sampling temperature; unset: 0 for every pass but the benchmark judge (the server's default there); a server that refuses it is asked again without
# timeout_secs = 120          # unset: 120, 900 for a loopback base_url (a local server)
# concurrency = 1
# structured_output = true    # ask the server for schema-constrained JSON answers (false: never)
# token_cap = 500000          # stop a command before its tokens pass this (--token-cap wins); unset: no cap

# A pass can use another model or server: `[llm.passes.<name>]` takes the keys above and falls back to
# `[llm]` for the rest. Names: sources, brief, roles, business-files, contexts, glossary, entry-points, actors,
# domains, features, use-cases, rules, confidence, reconcile, benchmark judge, ask.
# [llm.passes.domains]
# model = "anthropic/claude-sonnet-4.5"   # a pass that sets only another provider, on that provider's endpoint, takes its recommended model
# base_url = ""               # empty: the provider's own endpoint instead of [llm]'s base_url
# api_key_env unset: [llm]'s variable on [llm]'s endpoint, the provider's own variable on its own endpoint

[ingest]
extra_ignore = []                              # in addition to .gitignore
existing_docs_paths = ["docs", "README.md"]    # Markdown taken as input
# max_files = 500

[output]
docs_dir = "docs"
# language = "French"  # the language of the generated docs: a name, or en, fr, de, es, it, pt, nl; unset: the model picks (English in practice). Changing it redoes the writing passes; the headings of the docs and the labels of the web interface are in French for French (fr, French, Français or a regional tag such as fr-FR, in any case and accents), English for any other

[pipeline]
domains_from = "surface"  # "surface" (default): domains from the entities and entry points, features from the entry points; "contexts": a large application documented a bounded context at a time (see below). "files" was removed (ADR 0035)
rules = true              # state the business rules of each feature; false: a cheaper run (the rules are about 40% of the input tokens)
# business_read = false   # each pass reads the business files alone: for a small library, where the joint reading finds fewer entry points

# [rules]                 # put back what the rules pass set aside by mistake (listed in the debt report); kept by --force
# keep_features = ["email-verification"]    # not features about tests: their rules are stated
# keep_rules = ["orders-2"]                 # rules dropped as noise, published anyway (no LLM call)
```

**A large application, in several runs.** With `domains_from = "contexts"`, `retrodoc contexts` (or the first
`generate`) maps the application into bounded contexts from the names of its entry point files and one LLM call
(`contexts.yaml`, editable: move a group, a folder or a file, rename a context); each `generate` then documents the next
contexts not done, as many as fit `--max-files` (default 150 files; a context is never cut), or the ones you
name with `--context a,b`. A run reads only its slice, never redoes or changes the contexts already
documented (a rerun with nothing left to do calls no LLM), and the docs gather every context done; the output
lists the contexts left. An interrupted run resumes where it stopped. The technical files (roles `infra` and
`config`) are in no context; the files of a context made of layer folders (UI components, models) go to the contexts
that name them, and a catch-all context (`misc`, `other`) is spread the same way. `retrodoc contexts --force` maps
again, the saved support proposed to the call: a new context that holds most of the files of
a saved one takes its slug and name, so a context documented stays done while its files and the files read for it did not change.

A pass whose model changes is redone on the next run (the model is part of what its cache is compared
with); the first run after upgrading to this behavior redoes every pass once. `roles.yaml`,
`roles-unmatched.yaml`, `signal-sources.yaml`, `business-files.yaml`, `contexts.yaml` and `product.yaml` are the exception: they stay until `--force`.
A suggested split, **not benchmarked yet**: the strong model on `brief`, `domains` and `features`, which
frame everything else, and a cheap or local one in `[llm]` for the many extraction calls (`roles`,
`glossary`, `entry-points`, `actors`, `confidence`). Measure it against one model for all with
`just benchmark` (the `quality-benchmark` skill: quality and cost, which the recap splits per pass and model).

Intermediate artifacts (file roles, glossary, entry points, domains, features, use cases…) are plain
YAML under `.retrodoc/cache/`. `roles.yaml`, `roles-unmatched.yaml`, `signal-sources.yaml` and `product.yaml` are meant to be edited by hand when the LLM gets them wrong.
`.retrodoc/cache/format.json` records their format: a cache written by an older RetroDoc is refused until
`retrodoc generate --force` writes it again (the older files moved to `.retrodoc/cache-format-<n>/`, your hand edits
to copy back), one written by a later RetroDoc until you update; the commands of a
single pass (`roles`, `glossary`…) refuse both.

## How it works

Ingestion → surface extraction (file roles, glossary, entry points) → actors → domains →
features → use cases → diagrams → business-language score → confidence → Markdown. Each stage is a
Rust module of the `retrodoc-pipeline` crate with its rationale in its `//!` doc; the overview is in
[docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md), and the design decisions are recorded in
[docs/adr/](./docs/adr).

The workspace has eleven crates with one-way dependencies: `retrodoc-cli`, `retrodoc-pipeline`,
`retrodoc-bench`, `retrodoc-agent`, `retrodoc-ingest`, `retrodoc-llm`, `retrodoc-render`, `retrodoc-docs`, `retrodoc-mcp`, `retrodoc-web`, `retrodoc-core`.

## Development

```sh
just check                # fmt + clippy -D warnings + tests + specs + check-cardinal (needs `cardinal`, see docs/dev/agent-harness.md)
just test-skill-scripts   # test the scripts of the smoke-test and quality-benchmark skills (needs rust-script)
```

CI runs the Rust checks and the tests of the skill scripts (`.github/workflows/ci.yml`) and, from Cardinal (the shared harness), the specs, the synced files and the commit messages of pull requests (`.github/workflows/cardinal.yml`).

Commit messages follow Conventional Commits, see [.claude/skills/commit-message/conventional-commits.md](./.claude/skills/commit-message/conventional-commits.md). Agent-specific guidance is in
[CLAUDE.md](./CLAUDE.md).

## License

[MIT](./LICENSE).
