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
