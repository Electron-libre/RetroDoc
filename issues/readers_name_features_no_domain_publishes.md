---
priority: low
why: 'both cases are rare (a bucket feature set aside by the rules pass, a domains file missing or out of step with the features); the common case is fixed by WEB-125'
---
# Leave out of every reader the features no published domain holds

# Goal
The read model leaves out the features of the `uncategorized` bucket (WEB-125), but two readers still name features
no published domain holds: the coverage report, and every reader when `domains.yaml` is missing or out of step with
`features.yaml`. Expected: one rule, a feature is documented only under a published domain, applied to the coverage
report and to the read model whatever the state of `domains.yaml`.

# Findings
* 2026-12-01, `high` review of `issues/done/uncategorized_domain_in_the_web_ui.md` (code read, not reproduced on a run):
  `GeneratedDocs::debt_report` (`crates/retrodoc-docs/src/report.rs`) feeds `load_technical_features`,
  `SetAside::load` and `coverage.by_feature` unfiltered, so `_retrodoc/coverage-report.md` can list a bucket feature
  as set aside by the rules pass and advise to put it back with `keep_features`; a bucket rule in `keep_rules` is no
  longer counted as put back.
* Same review: with `domains.yaml` missing or unreadable (`DomainMap::load(..).unwrap_or_default()`), no domain is
  published and every feature page's breadcrumb links to `/domains/<slug>`, which answers 404 (pre-existing).

# Approach
1. Reproduce both on a fixture: a bucket feature set aside, and a run with `domains.yaml` removed.
2. Filter the inputs of `debt_report` by the features the read model holds.
3. For a missing or stale `domains.yaml`: keep only the features of a published domain, or refuse the cache as
   unreadable; propose which at validation.

# Specs
* `specs/web-ui.md` (WEB-125), `specs/debt-view.md` or the spec of the coverage report.

# Milestone
A public beta

# Resources
* `crates/retrodoc-docs/src/read_model.rs`, `crates/retrodoc-docs/src/report.rs`, `crates/retrodoc-core/src/report/`,
  `crates/retrodoc-web/tests/uncategorized.rs` (the crawl to reuse).
