---
id: EDM
status: accepted
adrs: [0020]
---

# Domains with no feature

## Intent

The domains pass names the domains before the features pass groups the entry points into features, so a domain
can end up holding no feature: the model named it for entities alone, or every feature of it was set aside as
technical. A domain page with no feature is the first thing a reader meets and tells them nothing; the docs leave
such a domain out and the debt report says it was left out. Conversely, a feature is documented only under a published
domain: no reader names a feature whose domain the docs don't publish.

## Requirements

### Behaviour

- **EDM-1** (deterministic) A domain with no feature (no feature of `features.yaml` belongs to it) must not get a
  page under `functional/`.
- **EDM-2** (deterministic) A domain with no feature must not be listed in the agent index (`llms.txt`).
- **EDM-3** (deterministic) A domain with no feature must not be listed by the read model of the MCP server and the
  web interface.
- **EDM-4** (deterministic) A domain with no feature must not be an item of the reconciliation with the project's
  own docs.
- **EDM-5** (deterministic) The debt report must list each domain with no feature, with its name and the number of
  its features set aside as technical.
- **EDM-6** (deterministic) A domain with no feature must not be a row of the domain table of the debt report.
- **EDM-7** (deterministic) A feature whose domain is not published (no domain of `domains.yaml` but the
  "uncategorized" bucket has its slug, `domains.yaml` missing or unreadable included) must not be shown, nor its use
  cases and rules, by the read model of the MCP server, the web interface, the agent of `ask` and `chat`, and the
  Markdown docs.
- **EDM-8** (deterministic) The debt report (`retrodoc report`, `_retrodoc/coverage-report.md`) must not name a
  feature the docs leave out (EDM-7, the features of the "uncategorized" bucket included): not among the features
  set aside by the rules pass, nor by the rules it dropped as noise, nor by the entry points its use cases leave out;
  a technical feature set aside is listed only when its domain is a domain of `domains.yaml` other than the bucket.
- **EDM-10** (deterministic) The debt view (`/debt` of `retrodoc ui`) must list the source files of a feature left
  out because `domains.yaml` lacks its domain, or is missing, among the files with no domain.

- **EDM-11** (deterministic) A `generate` with `domains_from = "contexts"` must save in `domains.yaml` the domain
  of every context of the map that holds a feature of `features.yaml`, a context documented by an earlier run, edited
  since and not in this run included, so that its features stay shown until a run documents the context again; a
  context no run documented gets no domain.

### Contract

- **EDM-9** (deterministic) Loading the docs of a run whose `features.yaml` holds features of no published domain
  other than the bucket's must log one warning per process that gives their number and says they are left out until
  a `retrodoc generate` writes their domain.

## Scenarios

- **EDM-H1** (happy; EDM-7, EDM-8) Given a run whose `uncategorized` bucket holds a feature set aside by the rules
  pass, with a rule dropped as noise and an entry point its use cases leave out, when the debt report is written,
  then the report names neither the feature nor its rule, and the other features are listed as before.
- (EDM-1, EDM-2) Given the domains `orders` and `feeds`, and features in `orders` only, when the docs are rendered,
  then `functional/orders/README.md` is written, no `functional/feeds/` exists and `llms.txt` does not name `feeds`.
- (EDM-5) Given the domain `operations` whose two features were both set aside as technical, when the debt report is
  written, then it lists `operations` among the domains with no feature, with 2 features set aside.

- (EDM-7, EDM-9) Given a run whose `domains.yaml` was removed, when `retrodoc ui` serves it, then no page lists a
  feature, a crawl from the home page meets no 404, and one warning says how many features were left out.
- (EDM-10) Given a run whose `domains.yaml` was removed, then the debt page lists the files of its features as files
  with no domain, each once.
- (EDM-7) Given a `domains.yaml` that lacks the domain of one feature (out of step with `features.yaml`), when the
  docs are read, then that feature, its use cases and rules are left out and the others are shown.
- (EDM-11) Given the contexts `orders` and `riders`, both documented then a file of each edited, when `generate`
  runs with a budget that takes `orders` only, then `domains.yaml` holds the domains `orders` and `riders`, and the
  features of `riders` are still shown.
- (EDM-11) Given a context of the map never documented, whose slug a feature saved by a run of
  `domains_from = "surface"` names, when a contexts run documents another one, then `domains.yaml` holds no domain for
  it.
- (EDM-8) Given a rule of a bucket feature listed in `keep_rules`, when the debt report is written, then it is
  listed neither as set aside nor as put back.

## Non-goals

- Keeping the domains pass from naming a domain with no resource: the domains pass is unchanged, the docs drop
  what it names that no feature fills.
- Removing the domain from `domains.yaml`: the artifact of the domains pass stays as the pass wrote it.
- The "uncategorized" bucket: it is already left out of the docs.
- Refusing the cache when `domains.yaml` is missing or out of step: the readers show what the Markdown docs show, and
  the next `retrodoc generate` writes the domains again.
- The snapshots of the run history saved before EDM-7 keep the features of a domain `domains.yaml` lacked: the
  history page lists them removed once, against the first run saved after it.
- Keeping the domain of a context the map no longer has (a map redone with `--force`): its features stay in
  `features.yaml` and are left out by EDM-7 until a run documents their files again.
- Moving a feature of an unpublished domain to another domain: it stays in `features.yaml` as the features pass
  wrote it.
