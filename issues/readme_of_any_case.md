---
priority: high
why: 'a tester whose README is not named README.md gets every item reported undocumented and no reconciliation, with no message; the beta would read as broken on such repositories'
---
# Read the root README whatever the case of its name

# Goal
`retrodoc init` writes `existing_docs_paths = ["docs", "README.md"]`, and the loader skips a configured path that
does not exist with no message. On a case-sensitive file system a `readme.md` or `Readme.md` is not read: the
reconciliation pass is turned off for want of a document and the report lists every item as undocumented, while the
business reading does read the file. Expected: the root README is read as existing documentation whatever the case
of its name, and a configured path that matches nothing is reported.

# Findings
* 2026-11-30, spring-petclinic-rest (`3c1dadd`), deepseek-chat (`docs/findings.md` §17): its README is `readme.md`;
  the estimate and the run said `reconcile off in this run`, the report's existing documentation table lists all
  135 items as undocumented, while 4 business rules cite `readme.md`, section "Basic Authentication".
* `crates/retrodoc-ingest/src/existing_docs.rs`, `load_existing_docs`: `if !abs.exists() { continue; }`, a test
  (`missing_configured_path_is_skipped_silently`) fixes that silence.

# Approach
1. Match a configured file path with no exact hit against the entries of its directory ignoring case (one hit
   taken, several: the exact name or the first in order, said in the log).
2. Or let `init` write the name of the README it finds at the root (`README*` of any case, `.md` or `.markdown`).
3. In both cases, a configured path that matches nothing prints one line (`scan`, `generate`), so the tester knows
   the reconciliation reads nothing.

# Specs
* The spec of the existing docs reading (find it with `skill:write-spec`; `specs/docs-reconciliation.md` names the
  pass that reads them), a requirement for the case and one for the message.

# Milestone
A public beta

# Resources
* `crates/retrodoc-ingest/src/existing_docs.rs`, `crates/retrodoc-core/src/config.rs`, `docs/findings.md` §17.
* The saved run `beta_on_other_stacks-e1381bc-spring-petclinic-rest` of the runs directory (a `generate` after the fix
  asks only the reconciliation, about 10 calls).
