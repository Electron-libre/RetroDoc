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
- **WEB-4** (deterministic) The home page must list every domain of the last run with its name, its description, its
  confidence and its numbers of features and use cases.
- **WEB-5** (deterministic) Every page must show the tree of the domains, their features and the use cases of each
  feature, each item a link to its page.
- **WEB-6** (deterministic) withdrawn: moved to WIT-9 (`specs/web-items.md`).
- **WEB-7** (deterministic) withdrawn: moved to WIT-10 (`specs/web-items.md`).
- **WEB-8** (deterministic) A path the interface does not serve must be answered with the status 404 and the
  not-found page.
- **WEB-9** (deterministic) On a repository initialized but with no run yet, the home page must answer with the status
  200 and say to run `retrodoc generate`.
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
- **WEB-26** (deterministic) The page of a file the docs cite, `/code/<path>`, must show its lines numbered, within the
  window `read_source` serves: from the first line, 200 lines by default and 400 at most, a line longer than 400
  characters cut.
- **WEB-27** (deterministic) With `?lines=<start>-<end>` (or `?lines=<start>`), the page of a file must show its lines
  from 10 before `start` to 10 after `end`, within the window of WEB-26, and mark the lines `start` to `end` as cited.
- **WEB-28** (deterministic) The page of a file must list the last 10 commits that changed it, each with its short
  hash, its date and its subject, without its author.
- **WEB-29** (deterministic) The page of a file must list the features, the use cases and the business rules that cite
  it, each a link to its page (a rule to the page of its feature).
- **WEB-30** (deterministic) The page of a file must be flagged as stale when the file was modified or deleted since
  the run.
- **WEB-31** (deterministic) The status 404 and the not-found page must answer a `/code/` path that is not a plain
  path inside the repository, or that no feature, step or rule cites and no item of the debt page lists (DBT-21).
- **WEB-32** (deterministic) The page of a cited file must say why and show none of its lines when `read_source`
  refuses to show it (a symbolic link on its way, deleted, binary, larger than 1 MB, a range past its end).
- **WEB-33** (deterministic) Each cited line of a step, source file of a feature and code evidence of a rule must be a
  link to the page of its file, at its lines when it has some.
- **WEB-34** (deterministic) The files page, `/files`, must show the tree of the source files of the last run (those
  whose hash it recorded, those the docs cite and those the debt page lists), each directory with the number of its
  files cited out of its files, each file with the number of features, use cases and rules that cite it.
- **WEB-35** (deterministic) On the files page, a cited file must be a link to its page.
- **WEB-36** (deterministic) On the files page, a file no doc cites must be flagged `not cited`, with a link to its
  page only when an item of the debt page lists it (DBT-21).
- **WEB-37** (deterministic) Every page must link to the files page.
- **WEB-38** (deterministic) The page of a file whose window ends before its last line must link to the page showing
  the next lines, `?from=<line>`, which shows the window from that line with no line marked.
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
- **WEB-47** (deterministic) The page of a collected doc, `/docs/<path>`, must show the Markdown doc of the
  repository at that path, among those `retrodoc generate` reads, rendered as HTML.
- **WEB-48** (deterministic) Each heading of a collected doc page must carry the anchor `anchor` gives its text, the
  one the links of WIT-15 point to.
- **WEB-49** (deterministic) The raw HTML of a collected doc must be shown as text, not as markup.
- **WEB-50** (deterministic) A link or an image of a collected doc must be shown as its text alone when its URL has a
  scheme other than `http`, `https` or `mailto`.
- **WEB-51** (deterministic) The status 404 and the not-found page must answer a `/docs/` path that is not one of the
  collected docs.
- **WEB-52** (deterministic) Every page must link to the rules page and to the actors page.
- **WEB-53** (deterministic) The rules page, `/rules`, must list every business rule of the last run, in the order of
  the run, each with its statement, its kind, its confidence, its evidence as on the page of its feature (WEB-33), and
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
- **WEB-61** (deterministic) On the page of a cited file, a rule that cites it must link to its item on the page of
  its feature (`#rule-<slug>`).
- **WEB-62** (deterministic) The name of the application must be the `name` of the `[project]` section of
  `retrodoc.toml` when it is set and not blank, else the name of the directory of the repository.
- **WEB-63** (deterministic) Every page must show the name of the application in its header and end its title with
  ` · <name>`.
- **WEB-64** (deterministic) The home page must have the name of the application as its heading and, when the saved
  product brief (`.retrodoc/cache/product.yaml`) has a purpose, show that purpose under it.
- **WEB-65** (deterministic) The home page must show, in this order, the heading and purpose of WEB-64, the users of
  the saved product brief when it has some, a "Start here" section, then the domains of WEB-4.
- **WEB-66** (deterministic) The "Start here" section of the home page must link to the map, actors, glossary, rules,
  files and debt pages, each with one line saying what the page holds and its count (domains, actors, concepts, rules,
  cited files of the run, debt items).
- **WEB-67** (deterministic) The header of every page must group its links under "Read" (the map and actors pages),
  "Look up" (the glossary, rules and files pages) and "Audit" (the debt page, DBT-13, the dashboard, AUD-9, and the history page, HPG-15), each link with a title saying
  what its page holds.
- **WEB-68** (deterministic) withdrawn: moved to WIT-5 (`specs/web-items.md`).
- **WEB-69** (deterministic) Every page must end with a credit line showing the Meta Lambda logo, served from
  `/assets/`, and the text "Made by Meta Lambda", a link to `https://meta-lambda.com`.
- **WEB-70** (deterministic) The map page, `/map`, must keep the source of a graph with a node per domain of the last
  run, labelled with its name and its numbers of features and use cases, and an edge between two domains that share
  a concept, labelled with the names of the concepts they share, the first 3 by name then the number of the others.
  A domain uses a concept when one of the use cases of its features uses it (WEB-46).
- **WEB-71** (deterministic) The map page must list each domain as a link to its map, `/map/<domain>`, with the
  concepts it shares with each other domain, each concept a link to `/glossary#<anchor of its name>`.
- **WEB-72** (deterministic) The map of a domain, `/map/<domain>`, must keep the source of a graph with a node per
  feature of the domain, labelled with its name and its number of use cases, a node per human actor of their use
  cases with an edge to each feature it starts a use case of (solid) or only takes part in (dotted), and a node per
  concept their use cases use with an edge to each feature that uses it.
- **WEB-73** (deterministic) The map of a domain must list each of its features as a link to its page, with its human
  actors, each a link to its page (WAC-5), and its concepts, each a link to `/glossary#<anchor of its name>`.
- **WEB-74** (deterministic) Each node of a map graph must have an id in its source that the link of its item in the
  list of the page carries as `data-node`, so the drawn node opens the page of that link.
- **WEB-75** (deterministic) Each label of a map graph must be written between double quotes, with a `#` of the docs
  written `#35;` and a double quote written `#quot;`.
- **WEB-76** (deterministic) The page of a domain must link to its map.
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
- **WEB-116** (deterministic) The home page must show, under its heading and purpose, a primary button to the debt
  page labelled with the number of its items when the run has some, to the map page when it has none, and no button
  when the run has no domain (WEB-117 says what to do).
- **WEB-117** (deterministic) The home page and the map page of a run with no domain must say why (no source file
  was grouped into a domain) and what to run: `retrodoc scan` to see the source files the run reads, then
  `retrodoc generate`.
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
- **WEB-126** (deterministic) A remote image of a collected doc, of a narrative (WIT-8) or of an answer or a proposal
  of the ask page (`specs/web-ask.md`) must be shown as its alt text (its URL when the alt text is blank), as the text of a link
  to its URL, or alone inside a link, and never as an `<img>`. An image is
  remote when its URL has the scheme `http` or `https`, or opens on two characters each `/` or `\` (a URL of the
  scheme of the page), the blanks and control characters ignored as WEB-50 ignores them; any other image of a safe
  URL stays an `<img>`.
- **WEB-127** (deterministic) Every response of the server must carry the header `Content-Security-Policy` with the
  value `default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri
  'none'; form-action 'self'`: the browser loads the scripts, the styles, the images, the fonts and the connections of
  a page from the server alone (inline styles and `data:` images allowed, the diagrams of `mermaid` and the styles
  of `htmx` need them).

## Scenarios

- (WEB-2) Given `--bind 127.0.0.1:0`, then the URL printed gives the port the system picked.
- (WEB-4) Given a domain with no feature, then it is not listed (EDM-3).
- (WEB-4) Given a domain with no confidence score yet, then it is listed without a confidence, not as low.
- (WEB-8) withdrawn: the feature pages are served (WIT-2); an unknown slug is WIT-16.
- (WEB-9) Given a repository where `retrodoc init` was never run, then the command fails like the other commands and
  asks to run `retrodoc init`.
- (WEB-13) Given a page of another site that resolves its own name to `127.0.0.1` (DNS rebinding), then its requests
  carry its name in `Host` and are refused; `localhost:8730`, `127.0.0.1:8730` and `[::1]:8730` are served.
- (WEB-10) Given a domain named `<script>alert(1)</script>`, then the page shows the name as text.
- (WEB-10, WEB-24) Given a diagram whose source holds `</pre><script>`, then the source is escaped like any text.
- (WEB-78) Given `language = "German"`, then the pages carry `lang="de"` and the fixed text stays English.
- (WEB-78) Given `language = "Japanese"`, then the pages carry no `lang`.
- (WEB-78) Given `language = "Français"` or `"fr-FR"`, then the pages carry `lang="fr"`.
- (WEB-24) Given a client whose `Accept-Encoding` does not name gzip, then the script, stored compressed, is refused
  with the status 406.
- (WEB-27) Given `?lines=` that is not a line or a range of lines, then the page shows the file from its first line,
  with no line marked.
- (WEB-27) Given `?lines=1-3`, then the window starts at line 1.
- (WEB-32) Given `?lines=` whose start is past the end of a file whose last lines are within the 10 lines before it,
  then the page says the range is past the end rather than showing those last lines.
- (WEB-32) Given an empty cited file, then the page says it is empty; with `?lines=`, that the range is past the end.
- (WEB-38) Given cited lines wider than the window, then the link to the next lines follows the last line shown.
- (WEB-28) Given a repository with no git history, then the page says the history is not available and still shows
  the lines.
- (WEB-30) Given a file with no recorded hash, then the page is not flagged.
- (WEB-31) Given `/code/../secret.txt`, `/code/%2E%2E/secret.txt` or a file of the repository no doc cites and the
  debt does not list, then the answer is 404 and holds none of its content.
- (WEB-32) Given a cited symbolic link to a file outside the repository, then the page says links are not followed
  and holds none of the target's content.
- (WEB-33) Given a cited reference with no line, then it links to the page of its file with no `lines`.
- (WEB-34) Given a cited file whose hash the run did not record (left out by the file budget), then it is in the tree.
- (WEB-34) Given a directory of two files of which one is cited, then it shows `1/2` cited.

- (WEB-40) Given an empty query, then the search page shows the box and no result, nor the not-documented answer.
- (WEB-40) Given more than 10 hits, then the 10 best are shown: the same as `retrodoc search` with its default limit.
- (WEB-41) Given a rule or a use case whose feature is not in the run (artifacts of an older run), then it is shown
  without a link.
- (WEB-10, WEB-42) Given a query `<script>`, then the words it names are shown as text.
- (WEB-45) Given a repository with no glossary saved, then the page says no concept was found.
- (WEB-46) Given a concept no use case uses, then it is listed with no use case.
- (WEB-47) Given a repository with no run yet, then its collected docs are still served.
- (WEB-47) Given a doc that opens on a YAML front matter, then the page shows the doc without it.
- (WEB-43) Given a repository with no run yet, then an `htmx` search gets a fragment that says to run `generate`.
- (WEB-43) Given the query `a`, then an `htmx` search gets an empty answer, and a submit the search page.
- (WEB-43, WEB-109) Given a box emptied, then the `htmx` search gets an empty answer and the panel closes.
- (WEB-109) Given more than 10 hits, then the panel shows the 10 of the search page and its link to the full page.
- (WEB-112) Given the last option active, when Down is pressed, then the first is active.
- (WEB-111) Given the focus in the question field of the ask page, when `/` is pressed, then it is typed there.
- (WEB-48) Given two headings with the same text, then both carry the same anchor, as the links of WIT-15 do.
- (WEB-50) Given `[x](javascript:alert(1))`, then the page shows `x` with no link; a relative link is kept.
- (WEB-53) Given a rule whose feature is not in the run (artifacts of an older run), then it is listed without a link,
  and no `?domain=` keeps it.
- (WEB-53) Given a run with no business rule, then the page says none was found rather than that none matches.
- (WEB-54) Given a filter whose value names no kind, domain or feature of the run, then no rule matches.
- (WEB-54) Given an empty filter value (`?kind=`), then it filters nothing, as when it is absent.
- (WEB-53) Given a repository with no run yet, then the rules page says to run `retrodoc generate`.
- (WEB-62) Given `name = "  "` under `[project]`, then the name is that of the repository's directory.
- (WEB-63) Given a repository with no run yet, then the page that says to run `retrodoc generate` names the
  application too.
- (WEB-64) Given a run whose brief was not written (`product.yaml` missing), then the home page shows the name and the
  domains, with no purpose.
- (WEB-65) Given a brief with no user, then the home page shows no users line.
- (WEB-66) Given a run with no business rule, then the rules link is still shown, with the count 0.
- (WEB-70) Given a run with a single domain, then the graph has its node and no edge.
- (WEB-70) Given a concept no use case uses, then it links no domain.
- (WEB-72) Given an actor that both starts a use case of a feature and takes part in another, then their edge is
  solid, once.
- (WEB-72) Given a step whose actor is a system, then it is no node of the map.
- (WEB-72) Given a primary actor the steps of the run name a system only, then it is no node of the map, as it is no
  human on the actors page; given a human step with a blank name, then it is no node either.
- (WEB-70, WEB-72) Given a repository with no run yet, then both pages say to run `retrodoc generate`.
- (WEB-75) Given a feature named `a"] --> x["b`, then its label stays one node: `a#quot;] --> x[#quot;b`; given
  `Ticket #12;`, then the label is `Ticket #35;12;`.

- (WEB-84) Given a page of another site posting a form to `http://127.0.0.1:8730/domains/billing`, then its `Origin`
  names that site and the request is refused; one with neither `Origin` nor `Referer` is refused too.
- (WEB-84) Given `Origin: null` (a sandboxed frame, a `file://` page), then the request is refused.

- (WEB-125) Given a run whose `uncategorized` domain holds a feature with a use case and a rule, then neither the
  rules, actors, glossary, debt, files and code pages nor the search list them, and a crawl of every page from the
  home page meets no 404; `/domains/uncategorized` answers 404 (WIT-16).

- (WEB-126) Given `![build](https://ci.example/badge.svg)` in a collected doc, then the page shows a link `build` to
  that URL and no `<img>`; given `![](https://ci.example/badge.svg)`, then the text of the link is the URL.
- (WEB-126) Given `[![build](https://ci.example/badge.svg)](https://ci.example/job)`, then the page shows one link
  `build` to the job, no link nested in it.
- (WEB-126) Given `![logo](//cdn.example/logo.png)` or `![logo](/\cdn.example/logo.png)`, then it is a remote image;
  given `![diagram](img/flow.png)`, then it stays an `<img>`.
- (WEB-126) Given an answer of the ask page holding `![x](https://evil.example/?q=secret)`, then the answer shows a link,
  which the browser does not follow until the reader clicks it.
- (WEB-127) Given a page, an asset, the not-found page or a refused request, then its response carries the policy.
- (WEB-127) Given a template, then it holds no `hx-on` attribute: `htmx` compiles its handler with `new Function`,
  which the policy blocks; the handlers of the ask page are listeners of `assets/ask.js`.

## Non-goals

- No synonym matching nor matching of a word being typed: the search, also as it is typed, is that of
  `retrodoc search` (`specs/docs-search.md`); a word is matched once typed whole.
- The delay of the search as it is typed is not adapted to the size of the run.
- The glossary shows no attributes nor associations of a concept, and has no page per concept.
- The files and images a collected doc links to are not served: only the collected Markdown docs are.
- No line of a file the docs don't cite is ever served: the files page shows only the path of such a file (ADR 0016).
- No syntax highlighting: the code is plain text with line numbers.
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
- The home page links to the debt page (`specs/debt-view.md`) only, not to the audit dashboard
  (`specs/audit-dashboard.md`), which counts nothing; the header links to both. Nor does it show the external systems and the open questions of the
  brief: only its purpose and its users.
- The colours of the interface (the charter of the Meta Lambda site) are no requirement: they are checked by eye, not
  by a test.
- The snapshots of the run history (`specs/run-history.md`) saved before WEB-125 keep the sections of the
  `uncategorized` bucket as the interface showed them then: the history page lists them removed once, against the
  first run saved after it, and its trends move by their weight.
- The docs are read once at start: the pages of a `generate` run while the server runs show after a restart of `ui`.
- The maps draw no use case: a domain of a large application has hundreds; they are counted on their feature. Nor do
  they draw use cases that call one another: the docs hold no such link.
- The layout of a map is that of `mermaid`, drawn by the browser: how it reads is checked by eye, not by a test.
- The browser enforces the policy of WEB-127: a test checks the header, not what a browser blocks. A link of a doc
  (`http`, `https`, `mailto`) is followed only when the reader clicks it: the policy doesn't cover a navigation.
