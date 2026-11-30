# Commands and smoke tests

```sh
cargo build --workspace                 # build everything
cargo test --workspace                  # run all tests
cargo test -p retrodoc-pipeline         # run one crate's tests
cargo test -p retrodoc-pipeline cache::tests::hash_changes_with_content  # run a single test
cargo clippy --workspace --all-targets  # lint (see Lints below — must be warning-free)
cargo clippy -p retrodoc-pipeline --lib  # the default build of the pipeline alone, without the `bench` feature the workspace turns on
cargo fmt --all                         # format
just check                              # `cardinal run project-check`: the `check_command` of `.claude/cardinal.toml` (fmt + clippy -D warnings + tests + check-cardinal), then check-specs
just check-cardinal                     # fail when a file synced from Cardinal (the shared harness) was edited locally (needs the `cardinal` binary: `cargo install --git <source in .claude/cardinal.toml> cardinal --locked`)
just check-specs                        # validate specs/*.md and trace their requirements to the tests (`// spec: ID`; needs `cardinal`)
just spec-coverage                      # test files that cite no requirement of an accepted spec, largest first
just test-skill-scripts                 # test the scripts of the smoke-test and quality-benchmark skills and of scripts/ (needs rust-script)
just screenshots <base-url> <label>     # screenshots of every page of a running `retrodoc ui` (docs/dev/web-ui.md)
just probe-schema <ollama|hybrid|deepseek|gemini|openrouter>   # one HTTP call: does the server reject, ignore or obey a strict JSON schema; also prints finish_reason and usage (`--max-tokens 8` forces a cut)
cargo run -q -p retrodoc-bench --example entry_points_replay -- benchmark/<repo>/entry-points.yaml <checkout> <runs dir>   # saved runs vs a hand-made entry points/actors reference (no LLM)
cargo run -q -p retrodoc-bench --example reference_evidence -- benchmark/<repo>/reference.yaml <checkout> [<run.json>...]   # evidence of the reference checked in the checkout; figures of saved reports without the disputed features (no LLM)
cargo run -q -p retrodoc-bench --example question_set -- benchmark/<repo>/questions.yaml benchmark/<repo>/reference.yaml <checkout>   # the question set of `retrodoc ask` checked: each documented question names a feature of the reference not disputed, no absent term of an undocumented one appears in the checkout (no LLM)
DEEPSEEK_API_KEY=x cargo run -q -p retrodoc-bench --example ask_replay -- <run dir> benchmark/<repo> <model> <out dir> [--max-rounds N] [--only all|docs] [--dry-run] [--rejudge]   # the question set asked to the agent of `retrodoc ask` on a saved run, with all the tools then without `read_source`/`git_log`, each answer judged (right, wrong or not documented by the LLM judge, a blank one not documented and the source hit by rule); writes `answers-<all|docs>.yaml` and `table.md`; `--dry-run` prints the group of each question (covered, uncovered, undocumented) with no LLM call, `--rejudge` judges the saved answers again (about 90 short judge calls, $0.02 on linkding); about $0.16 of agent calls for the two variants on linkding
cargo run -q -p retrodoc-bench --example pass_ratios -- <runs.yaml> [<out.yaml>]   # calls and tokens of each LLM pass of `generate` per unit of its input (1,000 characters read, domain, feature, use case, reconciled item; per run for the fixed passes) and per source file, and the yields of the artifacts, per application then median and range, from the first complete `generate` of saved runs; `runs.yaml` (`runs: [{path, application, commit, generates?, indicative?}]`) is kept outside git next to the runs (no LLM); prints on stderr how the estimates saved with the runs held
cargo run -q -p retrodoc-bench --example freeze_inputs -- <run dir> ~/retrodoc-runs/frozen/<repo> <repo> <commit> <model>   # copies the artifacts of a complete run as the frozen inputs of the replays of one pass (manifest with the model that wrote them) (no LLM)
DEEPSEEK_API_KEY=x cargo run -q -p retrodoc-bench --example pass_replay -- <domains|features|use-cases|rules> ~/retrodoc-runs/frozen/<repo> benchmark/<repo> <model> [runs] [--freeze-first] [--brief off|head] [--evidence on|off]   # one pass alone on frozen inputs, N times: items, recall and precision (strict, then with the judge's pairs), calls, tokens, seconds; `--freeze-first` (domains, features, use-cases) keeps the result of run 1 as the frozen one for the next replay; `--brief off` (features, use-cases) leaves the frozen product brief out of the prompts (`head`, the default, puts it at the head of the user prompt as `generate` does), `--evidence off` (features, use-cases, rules) leaves out the extracts of the signals of the `manifest.source_run` tree closest to each unit (`on`, the default, gives them as `brief.evidence` and `[pipeline] rules` do in `generate`; `off` on `rules` reproduces the rules baselines measured before 2026-10-31); `use-cases` and `rules` read the code of the tree named by `manifest.source_run`; `use-cases` measures the use cases (number, narratives, business language by the judge and by the deterministic score, steps, the share that cite code and the share the mechanical confidence checks pass), `rules` the rules stated and how many of the `rules` of `reference.yaml` a generated rule states by the judge; `RETRODOC_KEEP_RULES=<dir>` keeps the rules of each `rules` run as `rules-<n>.yaml`, `RETRODOC_KEEP_USE_CASES=<dir>` the use cases of each `use-cases` run as `use-cases-<n>.yaml`; `RETRODOC_KEEP_FEATURES=<dir>` the domains or features of each `domains` or `features` run as `<pass>-<n>.yaml` with its `judge-<n>.yaml`; about 2k prompt tokens a run for the domains 10k for the features, 275k for the use cases and 280k for the rules of linkding (without the evidence, not yet measured with it); on lobsters 4k for the domains, 26k for the features and 810k for the use cases (about $0.27 a run). Benchmark applications: `benchmark/linkding` and `benchmark/lobsters` (and `benchmark/vingilot`, its reference checked by its author); `benchmark/delivery_router` is a smoke repository only, its figures saturate
DEEPSEEK_API_KEY=x cargo run -q -p retrodoc-bench --example rules_judge_replay -- <model> [runs] [--prompt <file>] [--labels <dir>] [--keep <dir>] [--neighbours] <run dir>...   # the judgement per rule alone, N times, on the `rules-stated.yaml` of saved runs (statements fixed): rules dropped per class on top of the run's own judgement; `--prompt` a variant of the system prompt, `--labels <dir>/<run dir name>.tsv` (`<rule slug>\t<good|plumbing|screen|test|duplicate>`) adds the good rules and the noise dropped, `--neighbours` shows each feature the rules of the other features on the same files, `--keep` writes the class of each rule; about 230 short calls and 155k prompt tokens a replay of the seven saved runs of the ledger
cargo run -q --release -p retrodoc-bench --example parsed_slices -- [--detail] [--codegraph] <run dir>...   # slices of the entry-point files of saved runs, lexical vs parsed calls with the lexical fallback vs parsed calls alone: sizes, files in common and on one side, with `--detail` per file; the resolved slice (`Follow::ResolvedThenLexical`) against the lexical one; `--codegraph` adds the slice along the edges codegraph resolved, the pairs of files it links against the resolved references, the mix (those edges, else the lexical follow, per file) and its routes against the entry-point files, from the TSV exports of `<run dir>/.codegraph/` (export query in the doc of the example) (no LLM)
OPENROUTER_API_KEY=x cargo run -q -p retrodoc-bench --example placement_replay -- <model> <base url> <run dir> benchmark/<repo>/placement-sample.yaml   # placement of a labelled sample of entry points: JSON answer vs closed-answer readout (logprobs of one token) on a local OpenAI-compatible server: placed, acceptable, steadiness, time and tokens
```

Saved runs, frozen inputs and measure outputs live in `~/retrodoc-runs`; its `LEDGER.md` (outside git) lists the
measures already made and the runs to keep: read it before a replay, a benchmark or a smoke run, append a line after.

Release: `just release <version>` writes the `CHANGELOG.md` section but not the version of the binary; set
`[workspace.package] version` of `Cargo.toml` to `<version>` in the same commit (`cargo build` refreshes
`Cargo.lock`), before `just release <version> --tag`. The test `crates/retrodoc-cli/tests/version.rs` fails while
`retrodoc --version` differs from the newest `CHANGELOG.md` section. Pushing the tag runs
`.github/workflows/release.yml` (ADR 0059): it builds `retrodoc` for `x86_64-unknown-linux-musl`,
`aarch64-unknown-linux-musl` (static) and `aarch64-apple-darwin`, packages each with `scripts/package_release.rs` and
publishes a GitHub release with the archives, their `.sha256` and the notes of the `CHANGELOG.md` section, which
`install.sh` installs from (`specs/install.md`). Run by hand (`gh workflow run release.yml`), the workflow is a dry
run that keeps the archives as workflow artifacts. A local static build, as the workflow makes it: `rustup target add
x86_64-unknown-linux-musl`, then `LIBZ_SYS_STATIC=1 CC_x86_64_unknown_linux_musl=musl-gcc cargo build --release -p
retrodoc-cli --target x86_64-unknown-linux-musl` (`musl-gcc` from the `musl-tools` or `musl` package; the glibc `gcc`
links only where it does not fortify the sources by default). A clean release build with every grammar takes about 90 s on 24 cores; the stripped
static binary weighs 55 MiB, 13 MiB gzipped.

Scripts and dev commands are `just` recipes (`justfile`), `cardinal run` tools and `rust-script` files, not bash.

Registry note: this environment has no direct network access to `crates.io` (plain HTTP is blocked), but
`cargo build`/`cargo test`/`cargo clippy` work fine without `--offline` — cargo reaches the registry through
a path that works even though `curl https://crates.io` doesn't. Don't pass `--offline`; it fails on any
dependency not already in `~/.cargo/registry/cache`.

Manual CLI smoke test (no real OpenRouter call needed to check the error path):
```sh
cargo run -p retrodoc-cli -- init --path <target-repo>   # --provider deepseek for a DeepSeek key
cargo run -p retrodoc-cli -- scan --path <target-repo>
cargo run -p retrodoc-cli -- generate --path <target-repo> --estimate   # calls and tokens expected, no LLM call
OPENROUTER_API_KEY=... cargo run -p retrodoc-cli -- generate --path <target-repo>
cargo run -p retrodoc-cli -- ui --path <target-repo>   # then open the URL it prints (127.0.0.1:8730)
cargo run -p retrodoc-cli -- ui --ask --path <target-repo>   # with the ask page, LLM calls of the pass `ask` (needs the API key); each settling question logs its calls and tokens, then its tool calls
```

API keys may live in a git-ignored `.env` (read by the CLI at startup, `dotenvy`; variables already set win).
With `provider = "deepseek"` in `retrodoc.toml` the key is `DEEPSEEK_API_KEY`.
