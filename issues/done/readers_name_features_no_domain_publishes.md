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

# Tracking

Status: done, every deliverable committed; awaiting the close.

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
One rule for every reader: a feature is documented only under a published domain (a domain of `domains.yaml` other
than the bucket). The read model drops the others, with their use cases and rules, whatever the state of
`domains.yaml` (missing, unreadable, out of step), and logs one warning; the debt report names none of them.
Out of scope: refusing the cache, touching the pipeline or `features.yaml`.

## Plan
1. [x] Read model: generalise the bucket filter of `GeneratedDocs::load_with_edits` to "domain not published by
   `domains.yaml`", with one warning giving the count; verified by the crawl of `crates/retrodoc-web/tests/uncategorized.rs`
   rerun with `domains.yaml` removed and with a map out of step (no feature listed, no 404), and a warning test;
   makes true EDM-7, EDM-9. (autonomous)
2. [x] Debt report: filter the inputs of `GeneratedDocs::debt_report` (`SetAside` features and rules,
   `coverage.by_feature`, technical features by the domains of the map other than the bucket); verified by a test of
   the report on a run whose bucket feature was set aside, has a dropped rule in `keep_rules` and uncovered entry
   points; makes true EDM-8, EDM-H1. (autonomous)

3. [x] Review fixes of the `high` review: the EDM-9 warning once per process and worded for a domain a later run
   writes, the filters on sets, the history snapshots as a non-goal; verified by the EDM tests and `project-check`.
   (autonomous)
4. [x] Debt view: the files of the features left out for a domain `domains.yaml` lacks join the files with no
   domain; verified by a test of `/debt?kind=no_domain` with `domains.yaml` removed; makes true EDM-10. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: cefdad601022f2375a7864a4bef6bfe143560fd8
- `high` review, important findings (answered `ok`): the contexts run that drops the domain of a pending context
  becomes the issue `issues/done/pending_context_keeps_its_domain.md`; the files of the features left out join the files with no domain (deliverable 4).
- A missing or stale `domains.yaml`: the features of no published domain are left out with a warning, the cache is not refused (answer 1 a).

## Deliverable 1 summary
- done: `GeneratedDocs::load_with_edits` keeps only the features of a domain of `domains.yaml` other than the bucket,
  their use cases and rules; one warning counts the others outside the bucket. The WAC-3 scenario of a feature of an
  unlisted domain now expects it hidden (EDM-7); fixtures of `tools/tests.rs` and `debt_page.rs` save their domain.
- checks: tests pass, lint clean, `check-specs` clean for EDM/WAC, docs `docs/crates/docs.md` updated.
- red: EDM-7: `links answered 404: ["/domains/billing"]`; EDM-9: no warning line (`left: 0, right: 1`).
- Code review: no findings.
- file size: `crates/retrodoc-docs/src/tools/tests.rs` (1013) and `crates/retrodoc-web/tests/debt_page.rs` (912) were
  already over 800; they grow by one fixture each, a split by responsibility is a move of its own, out of this issue.

## Deliverable 2 summary
- done: `GeneratedDocs::debt_report` keeps the features set aside by the rules pass, their dropped rules and the
  coverage per feature to the features the docs hold, and the technical features set aside to the domains of the map
  but the bucket; spec EDM set `accepted`; README no longer says the coverage report may name bucket features.
- checks: tests pass, lint clean, `check-specs` clean, docs `README.md` and `docs/crates/docs.md` updated.
- red: EDM-H1, EDM-8: `the report names \`read-entry\`` (the report listed the bucket feature, its rule, its entry
  point and its technical feature).
- Code review: no findings.

## Deliverable 3 summary (fixes of the `high` review)
- done: warning once per process (`Once`, as REC-17) and reworded "until a `retrodoc generate` writes their domain";
  the left out features and the documented ones as `HashSet`s (a rule matched by its `<feature>-<n>` prefix); EDM
  non-goal on the history snapshots saved before EDM-7; EDM-9 reworded.
- checks: tests pass, lint clean, `check-specs` clean.
- red: none (no new behaviour; the EDM-9 test checks the new wording).
- `high` review findings: 5. Fixed: the double warning (nit), the nested scans (nit), the history diff (nit, a
  non-goal). Left for the user (important): a `contexts` run whose budget leaves out an edited context drops its
  domain from `domains.yaml` while `features.yaml` keeps its features, so they leave the web UI and MCP as they had
  already left the Markdown; the features left out leave no trace in the debt report but the warning.
- Code review (`low`): 1 finding, not fixed: a rule slug off the `<feature>-<n>` form would escape the filter; `belongs_to_feature` already demands `<feature>-<digits>`, and digits hold no `-`, so the split at the last `-` is the same test.

## Deliverable 4 summary
- done: `Uncovered::no_domain` adds, after the bucket's paths, the source files of the features left out (once each),
  so the debt view lists them as files with no domain; EDM-10 added and traced, spec stays `accepted`.
- checks: tests pass, lint clean, `check-specs` clean, docs `docs/crates/docs.md` updated.
- red: EDM-10: `app/pay-invoice.rb missing` from `/debt?kind=no_domain`.
- Code review (`low`): no findings.
