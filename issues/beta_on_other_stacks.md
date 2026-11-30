---
priority: high
why: 'a beta open to a wide public will meet stacks RetroDoc never ran on; what it supports must be measured before it is announced'
---
# Measure a generate on applications outside Ruby and Python

# Goal
Every real run so far was on Ruby or Python applications (the benchmark apps, the default smoke repository, a large
Rails application). A public beta will be tried on any stack. Expected: one `generate` on three public applications
of other stacks, what breaks or degrades written as dated findings, the issues they call for, and the list of stacks
the beta announces as supported, tried or unsupported.

# Findings
* 2026-11-30: tree-sitter parses 15 languages (`crates/retrodoc-ingest`, `tree_sitter_reference_languages` done),
  but the resolved references (`crates/retrodoc-ingest/src/resolve/`) exist for Ruby and Python only.
* 2026-11-30: the ledger holds no run on an application whose main language is not Ruby or Python.
* 2026-11-30: a benchmark run of linkding on `deepseek-chat` is about $0.2 to $0.4 (ledger, 2026-11-03), so three
  runs of applications of a similar size cost a few dollars.

# Approach
1. Pick with the user three public applications of a size close to linkding, of three stacks a wide public uses
   (candidates: TypeScript/Node, Java or Kotlin with Spring, Go or PHP), each with business features.
2. Per application: `generate --estimate`, the user's go, one `generate` on `deepseek-chat`, then `report` and a
   reading in `retrodoc ui`; note the warnings, the entry points found against the routes of the app, the domains,
   the empty or technical use cases, the calls and tokens per pass and the duration.
3. Write the findings in `docs/findings.md`, one issue per defect worth fixing before the beta, and the support
   statement the README of the beta will carry.

# Milestone
A public beta

# Resources
* `specs/language-agnostic.md`, `specs/resolved-references.md`, `docs/crates/core-ingest.md`.
* Skills `smoke-test`, `quality-benchmark`; the measures ledger.

# Hints
* Paid runs: estimate first and ask before each; record each in the ledger.
* Public applications only, so they may be named in the findings.
