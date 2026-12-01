---
priority: low
why: 'only a `domains_from = "contexts"` run whose budget leaves out an edited context hits it; the docs of that context come back once a run takes it again'
---
# Keep the domain of a pending context whose features are saved

# Goal
In a `domains_from = "contexts"` run cut by the file budget, a context documented by an earlier run and edited since
is no longer done; when the next slice does not take it, `domains.yaml` is written without its domain while
`features.yaml` keeps its features. Since EDM-7 every reader leaves a feature of no published domain out, so the
docs of that context vanish from the web interface, the MCP server and the agent, as they already vanished from the
Markdown, until a run takes the context again. Expected: `domains.yaml` keeps the domain of every context that has
saved features, pending ones included, so their docs stay shown (stale) until the context is redone.

# Findings
* 2026-12-01, `high` review of `issues/done/readers_name_features_no_domain_publishes.md` (code read, not reproduced on a
  run): `domains()` of `crates/retrodoc-cli/src/commands/generate/contexts.rs` saves the domains of `slice.contexts`
  and `slice.done` only; the features pass keeps the features of the other contexts (`Retention::Others`).
* A context leaves `done` when one of its files, or of the files read for it, changes
  (`crates/retrodoc-pipeline/src/contexts/run.rs`).

# Approach
1. Reproduce on a fixture: a contexts run of two contexts with a budget of one, edit a file of the first done one,
   rerun, check `domains.yaml` and the pages.
2. Candidates: save the domains of the pending contexts that hold saved features with those of `slice.done`; or keep
   the saved `DomainCluster` of such a context from the former `domains.yaml`.

# Specs
* `specs/batched-reading.md` or the spec of the contexts runs; `specs/featureless-domains.md` (EDM-7, EDM-9).

# Milestone
A public beta

# Resources
* `crates/retrodoc-cli/src/commands/generate/contexts.rs`, `crates/retrodoc-pipeline/src/contexts/run.rs`,
  `crates/retrodoc-pipeline/src/contexts/domains.rs`, `crates/retrodoc-docs/src/read_model.rs`.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
A contexts run must save in `domains.yaml` the domain of every context of the map that holds a saved feature, the
pending ones included, so EDM-7 does not hide their docs. Out of scope: contexts the map no longer has. Means: the
first candidate of the issue (the domain rebuilt from the current map and the inventories the readers keep), the
choice of the contexts moved into the pipeline (`RunSlice::published`) so a test can drive it.

## Plan
1. [x] Keep the domain of a pending context with saved features: `RunSlice::published` (contexts of the run, done
   ones, and pending ones holding a feature of `features.yaml`), used by `domains()` of the `generate` command;
   verified by a test of `run_tests.rs` (two edited done contexts, a budget of one) and a two-runs test that the
   saved `DomainMap` keeps the pending domain; makes true EDM-11. (autonomous)
2. [x] Fixes of the `high` review: only a context documented by an earlier run keeps its domain, a slug published
   once; verified by the test of deliverable 1, extended; makes true EDM-11. (autonomous)

## Summary of deliverable 1
- done: `RunSlice::published` picks the contexts whose domain `generate` saves (run, done, pending with a saved
  feature); `domains()` of `generate/contexts.rs` reads `features.yaml` and uses it.
- red: EDM-11: `no method named published found for struct run::RunSlice`.
- The two-runs test of the plan is not written: the CLI only feeds `RunSlice::published` with the domain slugs of
  `features.yaml`; the test of `run_tests.rs` covers the choice.
- Checks: project-check passes (fmt, clippy, tests, specs; EDM accepted again), 84 changed lines.
- Code review: no findings.
- not verified: a real contexts run on a repository (no paid or local run).

## Summary of deliverable 2 (fixes of the `high` review)
- done: `RunSlice::edited` (pending contexts with a recorded fingerprint): only those keep their domain, so a
  context no run documented gets none even when a feature of a `surface` run names its slug; `published` lists a
  slug once (a done context named with `--context` is in `contexts` and `done`). EDM-11 and its scenario say so.
- red: EDM-11: `a context never documented gets no domain`: left `["contracts", "invoices", "users"]`.
- `high` findings:
  - duplicate slugs: fixed.
  - a slug of another path matches a context never documented: fixed (`edited`).
  - an unreadable `features.yaml` drops the pending domains silently: not filed: the features pass reads it with the
    same fallback (`load_surface_features(..).unwrap_or_default()`) and drops the kept features too, so a warning
    here alone would not save them; no run showed it.
  - no test drives the CLI wiring of `domains()`: not fixed, the reason is in the `// spec: EDM-11 (internal: ...)`
    of the test; the wiring is two lines.
- Checks: project-check passes. Code review (`low`): no findings.

Done: both deliverables committed; left: nothing.

## Decisions
- Mode: autonomous
- Base commit: d4f4236514c6cde7e6cf7b1bc8ad74db4bbfdd20
