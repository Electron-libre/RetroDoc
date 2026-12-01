---
id: WEB
status: accepted
adrs: [0039, 0044, 0048]
---

# Web interface

## Intent

`retrodoc ui` serves the docs of the last `generate` run to a human in a browser, so whoever takes an application
over browses its domains, features and use cases rather than reading the Markdown pages one at a time.

## Requirements

- **WEB-1** (deterministic) Without `--bind`, `retrodoc ui` must listen on `127.0.0.1:8730`.
- **WEB-2** (deterministic) With `--bind <addr>`, `retrodoc ui` must listen on that address.
- **WEB-3** (deterministic) `retrodoc ui` must print on stdout, once it listens, the URL of the home page.
- **WEB-4** (deterministic) withdrawn: moved to WHM-3 (`specs/web-home.md`).
- **WEB-5** (deterministic) Every page must show the tree of the domains, their features and the use cases of each
  feature, each item a link to its page.
- **WEB-6** (deterministic) withdrawn: moved to WIT-9 (`specs/web-items.md`).
- **WEB-7** (deterministic) withdrawn: moved to WIT-10 (`specs/web-items.md`).
- **WEB-8** (deterministic) A path the interface does not serve must be answered with the status 404 and the
  not-found page.
- **WEB-9** (deterministic) withdrawn: moved to WHM-9 (`specs/web-home.md`).
- **WEB-10** (deterministic) Every text that comes from the docs must be HTML-escaped in the pages.
- **WEB-11** (deterministic) The pages must load their scripts, stylesheet and images from the interface itself,
  under `/assets/`, and from no other host.
- **WEB-12** (deterministic) Serving the pages must not write any file in the repository other than
  `.retrodoc/reviews.json` and `.retrodoc/edits.json`, which only the form of a section sent from its page writes
  (`specs/section-form.md` SFM-3), and, with `--ask`, the usage history of its calls (WAK-23).
- **WEB-13** (deterministic) A request whose `Host` names neither `localhost` nor an IP address must be refused with the
  status 403.
- **WEB-14** (deterministic) With a `--bind` address that is not a loopback one, `retrodoc ui` must warn that the docs
  are reachable from other machines.
- **WEB-15** (deterministic) withdrawn: moved to WIT-1 (`specs/web-items.md`).
- **WEB-16** (deterministic) withdrawn: moved to WIT-2 (`specs/web-items.md`).
- **WEB-17** (deterministic) withdrawn: moved to WIT-3 (`specs/web-items.md`).
- **WEB-18** (deterministic) withdrawn: moved to WIT-11 (`specs/web-items.md`).
- **WEB-19** (deterministic) withdrawn: moved to WIT-4 (`specs/web-items.md`).
- **WEB-20** (deterministic) withdrawn: moved to WIT-12 (`specs/web-items.md`).
- **WEB-21** (deterministic) withdrawn: moved to WIT-13 (`specs/web-items.md`).
- **WEB-22** (deterministic) withdrawn: moved to WIT-14 (`specs/web-items.md`).
- **WEB-23** (deterministic) withdrawn: moved to WIT-15 (`specs/web-items.md`).
- **WEB-24** (deterministic) A page with a diagram must load the `mermaid` script from `/assets/` to draw it and keep
  the source of the diagram in the page; a page without a diagram must not load it.
- **WEB-25** (deterministic) withdrawn: moved to WIT-16 (`specs/web-items.md`).
- **WEB-26** (deterministic) withdrawn: moved to WCD-3 (`specs/web-code.md`).
- **WEB-27** (deterministic) withdrawn: moved to WCD-4 (`specs/web-code.md`).
- **WEB-28** (deterministic) withdrawn: moved to WCD-5 (`specs/web-code.md`).
- **WEB-29** (deterministic) withdrawn: moved to WCD-6 (`specs/web-code.md`).
- **WEB-30** (deterministic) withdrawn: moved to WCD-9 (`specs/web-code.md`).
- **WEB-31** (deterministic) withdrawn: moved to WCD-10 (`specs/web-code.md`).
- **WEB-32** (deterministic) withdrawn: moved to WCD-11 (`specs/web-code.md`).
- **WEB-33** (deterministic) withdrawn: moved to WCD-7 (`specs/web-code.md`).
- **WEB-34** (deterministic) withdrawn: moved to WCD-1 (`specs/web-code.md`).
- **WEB-35** (deterministic) withdrawn: moved to WCD-2 (`specs/web-code.md`).
- **WEB-36** (deterministic) withdrawn: moved to WCD-12 (`specs/web-code.md`).
- **WEB-37** (deterministic) Every page must link to the files page.
- **WEB-38** (deterministic) withdrawn: moved to WCD-13 (`specs/web-code.md`).
- **WEB-39** (deterministic) Every page must show a search box that sends its query to `/search?q=<query>` on
  submit, and as an `htmx` request while it is typed, 300 ms after the last change, the answer to a request still
  running replaced by that of the last one.
- **WEB-40** (deterministic) The search page must show the hits the index of `search_docs` returns for the query, by
  the same relevance rule (DSR-1, DSR-2), at most 10, grouped by kind in the order domain, feature, use case, rule,
  concept, collected doc, best first within a kind.
- **WEB-41** (deterministic) Each hit must show its title, its confidence when it has one, and be a link to its page:
  a domain, a feature or a use case to its page, a rule to its item on the page of its feature (`#rule-<slug>`), a concept to
  `/glossary#<anchor of its name>`, a collected doc to `/docs/<path>`.
- **WEB-42** (deterministic) With no hit, the search page must say the topic is not documented, give the number of
  entries DSR-2 left out when there are any, and name the words of the query no entry has (DSR-4, DSR-5).
- **WEB-43** (deterministic) A search request with the header `HX-Request` and without `HX-History-Restore-Request`
  must be answered with the hits panel of WEB-109 alone, without the layout of the page, empty when the query holds
  fewer than 2 characters once trimmed; any other with the full page, which shows the results of WEB-40 to WEB-42 in
  its content.
- **WEB-44** (deterministic) Every page must link to the glossary page.
- **WEB-45** (deterministic) The glossary page, `/glossary`, must list every concept of the glossary of the last run,
  sorted by name ignoring case, each with its definition, under a heading whose anchor is `anchor` of its name.
- **WEB-46** (deterministic) Each concept of the glossary page must list the use cases that use it, each a link to
  its page: a use case uses a concept when one of its steps cites a file the
  concept was read from, or when a business rule that applies to the use case names the concept.
- **WEB-47** (deterministic) withdrawn: moved to WCD-8 (`specs/web-code.md`).
- **WEB-48** (deterministic) withdrawn: moved to WCD-15 (`specs/web-code.md`).
- **WEB-49** (deterministic) withdrawn: moved to WCD-16 (`specs/web-code.md`).
- **WEB-50** (deterministic) withdrawn: moved to WCD-17 (`specs/web-code.md`).
- **WEB-51** (deterministic) withdrawn: moved to WCD-18 (`specs/web-code.md`).
- **WEB-52** (deterministic) Every page must link to the rules page and to the actors page.
- **WEB-53** (deterministic) The rules page, `/rules`, must list every business rule of the last run, in the order of
  the run, each with its statement, its kind, its confidence, its evidence as on the page of its feature (WCD-7), and
  a link to its item on the page of its feature (`#rule-<slug>`) labelled with the feature and its domain.
- **WEB-54** (deterministic) The rules page must keep only the rules of the kind `?kind=<kind>` (`validation`,
  `permission`, `state_transition`, `limit`, `computation`), of the domain `?domain=<slug>` and of the feature
  `?feature=<slug>`, each given, all of them when several are, and say no rule matches when none does.
- **WEB-55** (deterministic) The rules page must show a form whose choices are the kinds, the domains and the
  features of the run (each feature labelled with its domain), the ones of the query selected, in the shape of
  WEB-107, that asks the page again with them.
- **WEB-56** (deterministic) A rules request with the header `HX-Request` and without `HX-History-Restore-Request` must
  be answered with the list of the rules alone, without the layout of the page; any other with the full page.
- **WEB-57** (deterministic) withdrawn: moved to WAC-1 and WAC-6 (`specs/web-actors.md`).
- **WEB-58** (deterministic) withdrawn: moved to WAC-3, the matrix dropped (WAC-8).
- **WEB-59** (deterministic) withdrawn: moved to WAC-3.
- **WEB-60** (deterministic) withdrawn: moved to WAC-4.
- **WEB-61** (deterministic) withdrawn: moved to WCD-14 (`specs/web-code.md`).
- **WEB-62** (deterministic) The name of the application must be the `name` of the `[project]` section of
  `retrodoc.toml` when it is set and not blank, else the name of the directory of the repository.
- **WEB-63** (deterministic) Every page must show the name of the application in its header and end its title with
  ` · <name>`.
- **WEB-64** (deterministic) withdrawn: moved to WHM-1 (`specs/web-home.md`).
- **WEB-65** (deterministic) withdrawn: moved to WHM-2 (`specs/web-home.md`).
- **WEB-66** (deterministic) withdrawn: moved to WHM-4 (`specs/web-home.md`).
- **WEB-67** (deterministic) The header of every page must group its links under "Read" (the map and actors pages),
  "Look up" (the glossary, rules and files pages) and "Audit" (the debt page, DBT-13, the dashboard, AUD-9, and the history page, HPG-15), each link with a title saying
  what its page holds.
- **WEB-68** (deterministic) withdrawn: moved to WIT-5 (`specs/web-items.md`).
- **WEB-69** (deterministic) Every page must end with a credit line showing the Meta Lambda logo, served from
  `/assets/`, and the text "Made by Meta Lambda", a link to `https://meta-lambda.com`.
- **WEB-70** (deterministic) withdrawn: moved to WHM-11 (`specs/web-home.md`).
- **WEB-71** (deterministic) withdrawn: moved to WHM-6 (`specs/web-home.md`).
- **WEB-72** (deterministic) withdrawn: moved to WHM-12 (`specs/web-home.md`).
- **WEB-73** (deterministic) withdrawn: moved to WHM-7 (`specs/web-home.md`).
- **WEB-74** (deterministic) withdrawn: moved to WHM-13 (`specs/web-home.md`).
- **WEB-75** (deterministic) withdrawn: moved to WHM-14 (`specs/web-home.md`).
- **WEB-76** (deterministic) withdrawn: moved to WHM-8 (`specs/web-home.md`).
- **WEB-77** (deterministic) With `[output] language` naming French (`fr` or `French`, in any case), the fixed text
  of every page (headings, labels, links, titles of the links, the placeholder of the search box, the messages of the
  empty and not-found pages, but not the credit line of WEB-69) must be the French one; with no language or any other
  language, the English one.
- **WEB-78** (deterministic) The `<html>` element of every page must carry `lang` set to the tag of `[output]
  language` in `LANGUAGE_TAGS`, found as DLG-9 says, when it has one, `en` when no language is set, and no `lang` when the language has no
  tag.

- **WEB-79** (deterministic) withdrawn: moved to WIT-6 (`specs/web-items.md`).
- **WEB-80** (deterministic) withdrawn: moved to WIT-17 (`specs/web-items.md`).
- **WEB-81** (deterministic) withdrawn: moved to SFM-1, SFM-3 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-82** (deterministic) withdrawn: moved to WIT-18 (`specs/web-items.md`).
- **WEB-83** (deterministic) withdrawn: moved to SFM-9 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-84** (deterministic) A `POST` must be refused with the status 403, and nothing saved, unless its `Origin`
  header, else with no `Origin` its `Referer`, is `http://` followed by the value of its `Host` header.
- **WEB-85** (deterministic) withdrawn: moved to SFM-12 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-86** (deterministic) withdrawn: moved to SFM-13 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-87** (deterministic) withdrawn: moved to WIT-19 (`specs/web-items.md`).
- **WEB-88** (deterministic) withdrawn: moved to SFM-14 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-89** (deterministic) withdrawn: moved to WIT-20 (`specs/web-items.md`).
- **WEB-90** (deterministic) withdrawn: moved to WIT-21 (`specs/web-items.md`).
- **WEB-91** (deterministic) withdrawn: moved to WIT-7 (`specs/web-items.md`).
- **WEB-92** (deterministic) withdrawn: moved to WIT-22 (`specs/web-items.md`).
- **WEB-93** (deterministic) withdrawn: moved to SFM-1, SFM-9 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-94** (deterministic) withdrawn: moved to SFM-10 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-95** (deterministic) withdrawn: moved to SFM-11 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-96** (deterministic) withdrawn: moved to SFM-5 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-97** (deterministic) withdrawn: moved to SFM-9 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-98** (deterministic) withdrawn: moved to SFM-12, SFM-13 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-99** (deterministic) withdrawn: moved to SFM-14, SFM-15 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-100** (deterministic) withdrawn: moved to WIT-23 (`specs/web-items.md`).
- **WEB-101** (deterministic) The header of every page must link to the ask page, `/ask` (`specs/web-ask.md`), when
  `retrodoc ui` was started with `--ask`, and only then.
- **WEB-102** (deterministic) The form of a section (`specs/section-form.md` SFM-16) and the ask form must each hold an indicator that says,
  in the language of the interface, that the form is being sent, shown while its request runs (`hx-indicator`), and
  disable their buttons while it runs (`hx-disabled-elt`); the search form of the header and the filters of the debt
  and rules pages likewise hold such an indicator, their controls kept enabled.
- **WEB-103** (deterministic) withdrawn: moved to SFM-8 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-104** (deterministic) withdrawn: moved to SFM-8 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-105** (deterministic) withdrawn: moved to SFM-15 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-106** (deterministic) Every page must swap an error answer (4xx, 5xx) to an `htmx` request when it names
  its swap with the header `HX-Reswap` (WEB-105, WAK-40), and show any other error answer in a notice of the page
  that names its status, and its text when it is not HTML, leaving the form as it was; a request sent clears the
  errors of the form that sends it.
- **WEB-107** (deterministic) The filter forms of the debt (DBT-10) and rules (WEB-55) pages must offer the kinds as
  a group of radio choices (`fieldset`), the first "All" with an empty value, the kind of the query checked, "All"
  when the query gives none or an empty one; the domains and the features as selects whose first choice "All" has
  an empty value. The form asks the page again on any change (`hx-trigger="change"`, its URL pushed), and its submit
  button is inside `<noscript>`.
- **WEB-108** (deterministic) The list of the debt and rules pages, in the page and in the fragment of DBT-12 and
  WEB-56, must say how many filters the query gives a non-empty value (`1 active filter`, `2 active filters`) with a
  link that resets them, to the page with no query; with no active filter it shows neither.

- **WEB-109** (deterministic) The hits panel must list the hits of WEB-40 in its order, each with its title, the
  name of its kind, its confidence when it has one and the link of WEB-41, then a link to the search page of the
  query; with no hit, it says the topic is not documented, with the link to the search page.
- **WEB-110** (deterministic) The search box must be a combobox: `role="combobox"`, `aria-autocomplete="list"`,
  `aria-controls` naming the hits panel, `aria-expanded` true while the panel shows an answer; the panel a
  `role="listbox"` whose hits and link to the search page are each a `role="option"` with an `id` of its own.
- **WEB-111** (deterministic) On every page, the key `/` pressed outside a field (an input, a text area, a select,
  an editable element) must put the focus in the search box and select its text, and not be typed.
- **WEB-112** (deterministic) In the search box, the keys must drive the panel: the arrows Down and Up move its
  active option (`aria-activedescendant`, `aria-selected`), from the last to the first and back; Enter follows the
  link of the active option, and with none submits the box; Escape, and a click outside the box and the panel, close
  the panel.

- **WEB-113** (deterministic) withdrawn: moved to SFM-6 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-114** (deterministic) withdrawn: moved to SFM-2 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-115** (deterministic) withdrawn: moved to SFM-7 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-116** (deterministic) withdrawn: moved to WHM-5 (`specs/web-home.md`).
- **WEB-117** (deterministic) withdrawn: moved to WHM-10 (`specs/web-home.md`).
- **WEB-118** (deterministic) withdrawn: moved to WIT-8 (`specs/web-items.md`).
- **WEB-119** (deterministic) withdrawn: moved to WIT-24 (`specs/web-items.md`).
- **WEB-120** (deterministic) withdrawn: moved to WIT-25 (`specs/web-items.md`).
- **WEB-121** (deterministic) withdrawn: moved to SFM-5 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-122** (deterministic) withdrawn: moved to WIT-26 (`specs/web-items.md`).
- **WEB-123** (deterministic) withdrawn: moved to WIT-27 (`specs/web-items.md`).
- **WEB-124** (deterministic) Every page must show the RetroDoc logo then the name "RetroDoc" before the name of
  the application in its header and declare the RetroDoc logo as its icon, both served from `/assets/` as
  `image/svg+xml`.
- **WEB-125** (deterministic) The features of the domain that gathers what no domain claimed (`uncategorized`),
  their use cases and their business rules must be shown on no page of the last run and linked from none, as the
  Markdown docs leave them out (EDM): no page links to `/domains/uncategorized` nor to an item under it.
- **WEB-126** (deterministic) withdrawn: moved to WCD-19 (`specs/web-code.md`).
- **WEB-127** (deterministic) Every response of the server must carry the header `Content-Security-Policy` with the
  value `default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri
  'none'; form-action 'self'`: the browser loads the scripts, the styles, the images, the fonts and the connections of
  a page from the server alone (inline styles and `data:` images allowed, the diagrams of `mermaid` and the styles
  of `htmx` need them).

## Scenarios

- (WEB-2) Given `--bind 127.0.0.1:0`, then the URL printed gives the port the system picked.
- (WEB-8) withdrawn: the feature pages are served (WIT-2); an unknown slug is WIT-16.
- (WEB-13) Given a page of another site that resolves its own name to `127.0.0.1` (DNS rebinding), then its requests
  carry its name in `Host` and are refused; `localhost:8730`, `127.0.0.1:8730` and `[::1]:8730` are served.
- (WEB-10) Given a domain named `<script>alert(1)</script>`, then the page shows the name as text.
- (WEB-10, WEB-24) Given a diagram whose source holds `</pre><script>`, then the source is escaped like any text.
- (WEB-78) Given `language = "German"`, then the pages carry `lang="de"` and the fixed text stays English.
- (WEB-78) Given `language = "Japanese"`, then the pages carry no `lang`.
- (WEB-78) Given `language = "Français"` or `"fr-FR"`, then the pages carry `lang="fr"`.
- (WEB-24) Given a client whose `Accept-Encoding` does not name gzip, then the script, stored compressed, is refused
  with the status 406.

- (WEB-40) Given an empty query, then the search page shows the box and no result, nor the not-documented answer.
- (WEB-40) Given more than 10 hits, then the 10 best are shown: the same as `retrodoc search` with its default limit.
- (WEB-41) Given a rule or a use case whose feature is not in the run (artifacts of an older run), then it is shown
  without a link.
- (WEB-10, WEB-42) Given a query `<script>`, then the words it names are shown as text.
- (WEB-45) Given a repository with no glossary saved, then the page says no concept was found.
- (WEB-46) Given a concept no use case uses, then it is listed with no use case.
- (WEB-43) Given a repository with no run yet, then an `htmx` search gets a fragment that says to run `generate`.
- (WEB-43) Given the query `a`, then an `htmx` search gets an empty answer, and a submit the search page.
- (WEB-43, WEB-109) Given a box emptied, then the `htmx` search gets an empty answer and the panel closes.
- (WEB-109) Given more than 10 hits, then the panel shows the 10 of the search page and its link to the full page.
- (WEB-112) Given the last option active, when Down is pressed, then the first is active.
- (WEB-111) Given the focus in the question field of the ask page, when `/` is pressed, then it is typed there.
- (WEB-53) Given a rule whose feature is not in the run (artifacts of an older run), then it is listed without a link,
  and no `?domain=` keeps it.
- (WEB-53) Given a run with no business rule, then the page says none was found rather than that none matches.
- (WEB-54) Given a filter whose value names no kind, domain or feature of the run, then no rule matches.
- (WEB-54) Given an empty filter value (`?kind=`), then it filters nothing, as when it is absent.
- (WEB-53) Given a repository with no run yet, then the rules page says to run `retrodoc generate`.
- (WEB-62) Given `name = "  "` under `[project]`, then the name is that of the repository's directory.
- (WEB-63) Given a repository with no run yet, then the page that says to run `retrodoc generate` names the
  application too.

- (WEB-84) Given a page of another site posting a form to `http://127.0.0.1:8730/domains/billing`, then its `Origin`
  names that site and the request is refused; one with neither `Origin` nor `Referer` is refused too.
- (WEB-84) Given `Origin: null` (a sandboxed frame, a `file://` page), then the request is refused.

- (WEB-125) Given a run whose `uncategorized` domain holds a feature with a use case and a rule, then neither the
  rules, actors, glossary, debt, files and code pages nor the search list them, and a crawl of every page from the
  home page meets no 404; `/domains/uncategorized` answers 404 (WIT-16).

- (WEB-127) Given a page, an asset, the not-found page or a refused request, then its response carries the policy.
- (WEB-127) Given a template, then it holds no `hx-on` attribute: `htmx` compiles its handler with `new Function`,
  which the policy blocks; the handlers of the ask page are listeners of `assets/ask.js`.

## Non-goals

- No synonym matching nor matching of a word being typed: the search, also as it is typed, is that of
  `retrodoc search` (`specs/docs-search.md`); a word is matched once typed whole.
- The delay of the search as it is typed is not adapted to the size of the run.
- The glossary shows no attributes nor associations of a concept, and has no page per concept.
- The diagram is drawn by the browser: whether `mermaid` succeeds on an LLM-written diagram is not required, only that
  its source stays in the page.
- The rules page has no free-text filter: the search covers the rules (WEB-40).
- No authentication nor several repositories: the server is for the local user (a hosted mode needs its own ADR).
- No LLM call without `--ask` (ADR 0048, `specs/web-ask.md`): a review records a judgement and leaves the docs as they are; an edit (`specs/section-form.md`) is an overlay over the
  generated text, which the artifacts keep (`specs/section-edit.md`).
- The form of a section (`specs/section-form.md`) changes the name, the description and the narrative only: no steps, business rules nor glossary
  (`specs/section-edit.md`); no button per field brings one field back: emptying it does.
- No authentication of the reviewer: the author of a review is the `user.name` of the repository (REV-4), whoever
  sends the form.
- The look of the states of a form (the indicator, the notice that fades) is no requirement: it is checked by eye in
  `docs/dev/web-ui.md`; a test checks the markup that `htmx` reads, not what a browser draws.
- The name of the application is not asked of the LLM, nor read from the `origin` remote; the Markdown render and the
  MCP answers don't carry it.
- The colours of the interface (the charter of the Meta Lambda site) are no requirement: they are checked by eye, not
  by a test.
- The snapshots of the run history (`specs/run-history.md`) saved before WEB-125 keep the sections of the
  `uncategorized` bucket as the interface showed them then: the history page lists them removed once, against the
  first run saved after it, and its trends move by their weight.
- The docs are read once at start: the pages of a `generate` run while the server runs show after a restart of `ui`.
- The browser enforces the policy of WEB-127: a test checks the header, not what a browser blocks. A link of a doc
  (`http`, `https`, `mailto`) is followed only when the reader clicks it: the policy doesn't cover a navigation.
