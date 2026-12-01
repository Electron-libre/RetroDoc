---
id: WRL
status: accepted
adrs: [0039]
---

# Rules page of the web interface

## Intent

The rules page of `retrodoc ui` lists for whoever takes an application over every business rule of the last run
with its evidence, narrowed to a kind, a domain or a feature in one choice.

## Requirements

### Behaviour

- **WRL-1** (deterministic) The rules page, `/rules`, must list every business rule of the last run, in the order of
  the run, each with its statement, its kind, its confidence, its evidence as on the page of its feature (WCD-7), and
  a link to its item on the page of its feature (`#rule-<slug>`) labelled with the feature and its domain.
- **WRL-2** (deterministic) The rules page must keep only the rules of the kind `?kind=<kind>` (`validation`,
  `permission`, `state_transition`, `limit`, `computation`), of the domain `?domain=<slug>` and of the feature
  `?feature=<slug>`, each given, all of them when several are, and say no rule matches when none does.
- **WRL-3** (deterministic) The rules page must show a form whose choices are the kinds, the domains and the
  features of the run (each feature labelled with its domain), the ones of the query selected, in the shape of
  WEB-107, that asks the page again with them.

### Contract

- **WRL-4** (deterministic) A rules request with the header `HX-Request` and without `HX-History-Restore-Request` must
  be answered with the list of the rules alone, without the layout of the page; any other with the full page.

## Scenarios

- **WRL-H1** (happy; WRL-1, WRL-2) Given a run with rules of several kinds, domains and features, when the reader
  narrows `/rules` to the kind `limit`, to a domain or to a feature, then the page lists only the rules of that
  choice, in the order of the run, and says no rule matches when none does.
- (WRL-1) Given a rule whose feature is not in the run (artifacts of an older run), then it is listed without a link,
  and no `?domain=` keeps it.
- (WRL-1) Given a run with no business rule, then the page says none was found rather than that none matches.
- (WRL-2) Given a filter whose value names no kind, domain or feature of the run, then no rule matches.
- (WRL-2) Given an empty filter value (`?kind=`), then it filters nothing, as when it is absent.
- (WRL-1) Given a repository with no run yet, then the rules page says to run `retrodoc generate`.

## Non-goals

- The rules page has no free-text filter: the search covers the rules (WSR-2).
