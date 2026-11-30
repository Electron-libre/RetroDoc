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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
A configured path of `existing_docs_paths` with no exact hit is matched by case on its last name (approach 1, so
existing `retrodoc.toml` files are fixed too, not only new `init`s), and the commands that ingest warn of a path that
matches nothing or of the one picked among several case variants. Out of scope: `init` writing the README's name
(approach 2), case in the folders of a path, the readers (`search`, `ask`, MCP) staying silent.

## Plan
1. [ ] Case-insensitive paths and their warnings: `existing_docs` resolves each configured path (exact, else the
   entries of its folder ignoring case, first in byte order) and reports the unmatched and the ambiguous ones;
   `Workspace::ingest` warns of them; the silent-skip unit test replaced; verified by `scan` tests through the binary
   (new `crates/retrodoc-cli/tests/existing_docs_paths.rs`); makes true REC-18, REC-19, REC-20 (~300 lines).

2. [x] Fixes of the `high` review: every case variant read (REC-20 reworded), dangling links skipped, warnings
   once per path with or without a trailing slash and worded without the reconciliation; verified by `scan` and
   unit tests; makes true REC-18, REC-19, REC-20. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: a861523201baee6e6f191b2f7f8822c370182804
- Case compared on the last name of a path only (1 a); warnings from the commands that ingest only (2 a).
- REC-20 changed after the `high` review: every case variant is read, not the first in byte order with a warning;
  the first-only rule lost a project `Docs/` folder once `generate` had created `docs/` next to it.
- Approach 1 and 3 of the issue, not 2: the fix reaches the configs already written by `init`.

## Deliverable 1 summary
done: configured docs paths matched by case on their last name, the unmatched and picked ones warned of by the commands that ingest; spec REC accepted again.

| check | result |
|---|---|
| tests | pass (4 `scan` tests through the binary, 2 unit) |
| lint | pass |
| specs | pass, REC-18 to REC-20 traced |
| docs | README known issue removed, tutorial, `core-ingest.md`, `config.rs` |
| code review | see below |

red: REC-18, REC-19, REC-20: `scan` listed only `docs/guide.md` (left `["docs/guide.md"]`, right `["docs/guide.md", "readme.md"]`), no warning.

## Deliverable 2 summary
done: the 6 findings of the `high` review settled.

| check | result |
|---|---|
| tests | pass |
| lint | pass |
| specs | pass, REC-18 to REC-20 traced |
| docs | `core-ingest.md`, tutorial |
| code review | no findings |

red: REC-20: `every_case_variant_is_read` and `a_generated_docs_folder_leaves_the_project_docs_read` need every variant read.

High review findings:
1. `Docs/` lost once `generate` creates `docs/`: fixed, every case variant read (REC-20).
2. Dangling link stops ingestion: fixed, left out and warned of.
3. Duplicate doc: not a bug, `load_existing_docs` already dedups by path (now tested); warnings `docs`/`docs/` deduped.
4. Warning names the reconciliation: reworded. A `docs` holding only generated dirs not warned of: kept, the path
   exists and is read; REC-8 and REC-16 cover an empty corpus.
5. Configured spelling on a case-insensitive file system: fixed, the names come from the folder listing.
6. Case tests on macOS or Windows: gated to other systems.

Code review: no findings

not verified: a `generate` on the saved spring-petclinic-rest run (paid calls, not run).

decisions needed: REC-20 reworded (see `## Decisions`).
