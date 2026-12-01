---
id: WHM
status: accepted
adrs: [0039]
---

# Home page and maps of the web interface

## Intent

The home page of `retrodoc ui` tells whoever takes an application over what it is for and where to start
reading its docs, and its maps show how its domains, then the features of a domain, hang together through the
concepts and the actors they share.

## Requirements

### Behaviour

- **WHM-1** (deterministic) The home page must have the name of the application as its heading and, when the saved
  product brief (`.retrodoc/cache/product.yaml`) has a purpose, show that purpose under it.
- **WHM-2** (deterministic) The home page must show, in this order, the heading and purpose of WHM-1, the users of
  the saved product brief when it has some, a "Start here" section, then the domains of WHM-3.
- **WHM-3** (deterministic) The home page must list every domain of the last run with its name, its description, its
  confidence and its numbers of features and use cases.
- **WHM-4** (deterministic) The "Start here" section of the home page must link to the map, actors, glossary, rules,
  files and debt pages, each with one line saying what the page holds and its count (domains, actors, concepts, rules,
  cited files of the run, debt items).
- **WHM-5** (deterministic) The home page must show, under its heading and purpose, a primary button to the debt
  page labelled with the number of its items when the run has some, to the map page when it has none, and no button
  when the run has no domain (WHM-10 says what to do).
- **WHM-6** (deterministic) The map page must list each domain as a link to its map, `/map/<domain>`, with the
  concepts it shares with each other domain, each concept a link to `/glossary#<anchor of its name>`.
- **WHM-7** (deterministic) The map of a domain must list each of its features as a link to its page, with its human
  actors, each a link to its page (WAC-5), and its concepts, each a link to `/glossary#<anchor of its name>`.
- **WHM-8** (deterministic) The page of a domain must link to its map.

### Contract

- **WHM-9** (deterministic) On a repository initialized but with no run yet, the home page must answer with the status
  200 and say to run `retrodoc generate`.
- **WHM-10** (deterministic) The home page and the map page of a run with no domain must say why (no source file
  was grouped into a domain) and what to run: `retrodoc scan` to see the source files the run reads, then
  `retrodoc generate`.
- **WHM-11** (deterministic) The map page, `/map`, must keep the source of a graph with a node per domain of the last
  run, labelled with its name and its numbers of features and use cases, and an edge between two domains that share
  a concept, labelled with the names of the concepts they share, the first 3 by name then the number of the others.
  A domain uses a concept when one of the use cases of its features uses it (WEB-46).
- **WHM-12** (deterministic) The map of a domain, `/map/<domain>`, must keep the source of a graph with a node per
  feature of the domain, labelled with its name and its number of use cases, a node per human actor of their use
  cases with an edge to each feature it starts a use case of (solid) or only takes part in (dotted), and a node per
  concept their use cases use with an edge to each feature that uses it.
- **WHM-13** (deterministic) Each node of a map graph must have an id in its source that the link of its item in the
  list of the page carries as `data-node`, so the drawn node opens the page of that link.
- **WHM-14** (deterministic) Each label of a map graph must be written between double quotes, with a `#` of the docs
  written `#35;` and a double quote written `#quot;`.

## Scenarios

- **WHM-H1** (happy; WHM-1, WHM-2, WHM-3, WHM-4) Given a run with a product brief, when the reader opens the home
  page, then it shows the name of the application, its purpose and its users, a "Start here" section that says
  where to read, then the domains of the run.
- **WHM-H2** (happy; WHM-6, WHM-7, WHM-11, WHM-12) Given two domains whose use cases share concepts, when the
  reader opens `/map` and follows a domain, then the map draws the domains and lists each with the concepts it
  shares, and the map of the domain draws its features and lists each with its actors and concepts.
- (WHM-3) Given a domain with no feature, then it is not listed (EDM-3).
- (WHM-3) Given a domain with no confidence score yet, then it is listed without a confidence, not as low.
- (WHM-9) Given a repository where `retrodoc init` was never run, then the command fails like the other commands and
  asks to run `retrodoc init`.
- (WHM-1) Given a run whose brief was not written (`product.yaml` missing), then the home page shows the name and the
  domains, with no purpose.
- (WHM-2) Given a brief with no user, then the home page shows no users line.
- (WHM-4) Given a run with no business rule, then the rules link is still shown, with the count 0.
- (WHM-11) Given a run with a single domain, then the graph has its node and no edge.
- (WHM-11) Given a concept no use case uses, then it links no domain.
- (WHM-12) Given an actor that both starts a use case of a feature and takes part in another, then their edge is
  solid, once.
- (WHM-12) Given a step whose actor is a system, then it is no node of the map.
- (WHM-12) Given a primary actor the steps of the run name a system only, then it is no node of the map, as it is no
  human on the actors page; given a human step with a blank name, then it is no node either.
- (WHM-11, WHM-12) Given a repository with no run yet, then both pages say to run `retrodoc generate`.
- (WHM-14) Given a feature named `a"] --> x["b`, then its label stays one node: `a#quot;] --> x[#quot;b`; given
  `Ticket #12;`, then the label is `Ticket #35;12;`.

## Non-goals

- The home page links to the debt page (`specs/debt-view.md`) only, not to the audit dashboard
  (`specs/audit-dashboard.md`), which counts nothing; the header links to both. Nor does it show the external systems and the open questions of the
  brief: only its purpose and its users.
- The maps draw no use case: a domain of a large application has hundreds; they are counted on their feature. Nor do
  they draw use cases that call one another: the docs hold no such link.
- The layout of a map is that of `mermaid`, drawn by the browser: how it reads is checked by eye, not by a test.
