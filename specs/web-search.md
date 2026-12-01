---
id: WSR
status: accepted
adrs: [0039]
---

# Search and glossary of the web interface

## Intent

The search box of every page of `retrodoc ui` finds for whoever takes an application over the items of the docs
that name a topic as they type it, and the glossary page defines the concepts of the application with the use cases
that use them.

## Requirements

### Behaviour

- **WSR-1** (deterministic) Every page must show a search box that sends its query to `/search?q=<query>` on
  submit, and as an `htmx` request while it is typed, 300 ms after the last change, the answer to a request still
  running replaced by that of the last one.
- **WSR-2** (deterministic) The search page must show the hits the index of `search_docs` returns for the query, by
  the same relevance rule (DSR-1, DSR-2), at most 10, grouped by kind in the order domain, feature, use case, rule,
  concept, collected doc, best first within a kind.
- **WSR-3** (deterministic) Each hit must show its title, its confidence when it has one, and be a link to its page:
  a domain, a feature or a use case to its page, a rule to its item on the page of its feature (`#rule-<slug>`), a concept to
  `/glossary#<anchor of its name>`, a collected doc to `/docs/<path>`.
- **WSR-4** (deterministic) The hits panel must list the hits of WSR-2 in its order, each with its title, the
  name of its kind, its confidence when it has one and the link of WSR-3, then a link to the search page of the
  query; with no hit, it says the topic is not documented, with the link to the search page.
- **WSR-5** (deterministic) The glossary page, `/glossary`, must list every concept of the glossary of the last run,
  sorted by name ignoring case, each with its definition, under a heading whose anchor is `anchor` of its name.
- **WSR-6** (deterministic) Each concept of the glossary page must list the use cases that use it, each a link to
  its page: a use case uses a concept when one of its steps cites a file the
  concept was read from, or when a business rule that applies to the use case names the concept.

### Contract

- **WSR-7** (deterministic) With no hit, the search page must say the topic is not documented, give the number of
  entries DSR-2 left out when there are any, and name the words of the query no entry has (DSR-4, DSR-5).
- **WSR-8** (deterministic) A search request with the header `HX-Request` and without `HX-History-Restore-Request`
  must be answered with the hits panel of WSR-4 alone, without the layout of the page, empty when the query holds
  fewer than 2 characters once trimmed; any other with the full page, which shows the results of WSR-2, WSR-3 and WSR-7 in
  its content.
- **WSR-9** (deterministic) The search box must be a combobox: `role="combobox"`, `aria-autocomplete="list"`,
  `aria-controls` naming the hits panel, `aria-expanded` true while the panel shows an answer; the panel a
  `role="listbox"` whose hits and link to the search page are each a `role="option"` with an `id` of its own.
- **WSR-10** (deterministic) On every page, the key `/` pressed outside a field (an input, a text area, a select,
  an editable element) must put the focus in the search box and select its text, and not be typed.
- **WSR-11** (deterministic) In the search box, the keys must drive the panel: the arrows Down and Up move its
  active option (`aria-activedescendant`, `aria-selected`), from the last to the first and back; Enter follows the
  link of the active option, and with none submits the box; Escape, and a click outside the box and the panel, close
  the panel.

## Scenarios

- **WSR-H1** (happy; WSR-3, WSR-4) Given a run whose items name invoices, when the reader types `invoice` in the
  search box, then the panel lists the domain, the feature, the use case, the rule, the concept and the collected doc
  that match, each with its kind and a link to its page, then a link to the search page.
- **WSR-H2** (happy; WSR-6) Given a glossary whose concept `Invoice` is read from a file a step of `pay-by-card`
  cites, when the reader opens `/glossary`, then `Invoice` lists `pay-by-card` as a link to its page.
- (WSR-2) Given an empty query, then the search page shows the box and no result, nor the not-documented answer.
- (WSR-2) Given more than 10 hits, then the 10 best are shown: the same as `retrodoc search` with its default limit.
- (WSR-3) Given a rule or a use case whose feature is not in the run (artifacts of an older run), then it is shown
  without a link.
- (WSR-5) Given a repository with no glossary saved, then the page says no concept was found.
- (WSR-6) Given a concept no use case uses, then it is listed with no use case.
- (WSR-8) Given a repository with no run yet, then an `htmx` search gets a fragment that says to run `generate`.
- (WSR-8) Given the query `a`, then an `htmx` search gets an empty answer, and a submit the search page.
- (WSR-8, WSR-4) Given a box emptied, then the `htmx` search gets an empty answer and the panel closes.
- (WSR-4) Given more than 10 hits, then the panel shows the 10 of the search page and its link to the full page.
- (WSR-11) Given the last option active, when Down is pressed, then the first is active.
- (WSR-10) Given the focus in the question field of the ask page, when `/` is pressed, then it is typed there.

## Non-goals

- No synonym matching nor matching of a word being typed: the search, also as it is typed, is that of
  `retrodoc search` (`specs/docs-search.md`); a word is matched once typed whole.
- The delay of the search as it is typed is not adapted to the size of the run.
- The glossary shows no attributes nor associations of a concept, and has no page per concept.
