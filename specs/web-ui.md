---
id: WEB
status: draft
adrs: [0039, 0044, 0048]
---

# Web interface

## Intent

`retrodoc ui` serves the docs of the last `generate` run to a human in a browser, so whoever takes an application
over browses its domains, features and use cases rather than reading the Markdown pages one at a time.

## Requirements

### Behaviour

- **WEB-1** (deterministic) Without `--bind`, `retrodoc ui` must listen on `127.0.0.1:8730`.
- **WEB-3** (deterministic) `retrodoc ui` must print on stdout, once it listens, the URL of the home page.
- **WEB-5** (deterministic) Every page must show the tree of the domains, their features and the use cases of each
  feature, each item a link to its page.
- **WEB-37** (deterministic) Every page must link to the files page.
- **WEB-44** (deterministic) Every page must link to the glossary page.
- **WEB-52** (deterministic) Every page must link to the rules page and to the actors page.
- **WEB-63** (deterministic) Every page must show the name of the application in its header and end its title with
  ` · <name>`.
- **WEB-67** (deterministic) The header of every page must group its links under "Read" (the map and actors pages),
  "Look up" (the glossary, rules and files pages) and "Audit" (the debt page, DBT-13, the dashboard, AUD-9, and the history page, HPG-15), each link with a title saying
  what its page holds.
- **WEB-69** (deterministic) Every page must end with a credit line showing the Meta Lambda logo, served from
  `/assets/`, and the text "Made by Meta Lambda", a link to `https://meta-lambda.com`.
- **WEB-77** (deterministic) With `[output] language` naming French (`fr` or `French`, in any case), the fixed text
  of every page (headings, labels, links, titles of the links, the placeholder of the search box, the messages of the
  empty and not-found pages, but not the credit line of WEB-69) must be the French one; with no language or any other
  language, the English one.
- **WEB-128** (deterministic) The header of every page must show its links of "Read", "Look up" and "Audit"
  (WEB-67) as three menus folded at first sight, the search and the link to the ask page (WEB-101) kept in sight;
  each link named as the heading of its page.
- **WEB-129** (deterministic) The tree of the domains (WEB-5) must be folded on a window narrower than 48rem and
  open on a wider one, the item of the current page marked as current.
- **WEB-130** (deterministic) The edge of every field, select and chip must contrast at least 3:1 with the
  background and the surface of the design variables, no text of the stylesheet smaller than 12 px.
- **WEB-131** (deterministic) The prose of a page (descriptions, narratives, lists) must be no wider than 75
  characters; tables and diagrams keep the width of the content.
- **WEB-101** (deterministic) The header of every page must link to the ask page, `/ask` (`specs/web-ask.md`), when
  `retrodoc ui` was started with `--ask`, and only then.
- **WEB-124** (deterministic) Every page must show the RetroDoc logo then the name "RetroDoc" before the name of
  the application in its header and declare the RetroDoc logo as its icon, both served from `/assets/` as
  `image/svg+xml`.

### Contract

- **WEB-2** (deterministic) With `--bind <addr>`, `retrodoc ui` must listen on that address.
- **WEB-8** (deterministic) A path the interface does not serve must be answered with the status 404 and the
  not-found page.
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
- **WEB-24** (deterministic) A page with a diagram must load the `mermaid` script from `/assets/` to draw it and keep
  the source of the diagram in the page; a page without a diagram must not load it.
- **WEB-62** (deterministic) The name of the application must be the `name` of the `[project]` section of
  `retrodoc.toml` when it is set and not blank, else the name of the directory of the repository.
- **WEB-78** (deterministic) The `<html>` element of every page must carry `lang` set to the tag of `[output]
  language` in `LANGUAGE_TAGS`, found as DLG-9 says, when it has one, `en` when no language is set, and no `lang` when the language has no
  tag.
- **WEB-84** (deterministic) A `POST` must be refused with the status 403, and nothing saved, unless its `Origin`
  header, else with no `Origin` its `Referer`, is `http://` followed by the value of its `Host` header.
- **WEB-102** (deterministic) The form of a section (`specs/section-form.md` SFM-16) and the ask form must each hold an indicator that says,
  in the language of the interface, that the form is being sent, shown while its request runs (`hx-indicator`), and
  disable their buttons while it runs (`hx-disabled-elt`); the search form of the header and the filters of the debt
  and rules pages likewise hold such an indicator, their controls kept enabled.
- **WEB-106** (deterministic) Every page must swap an error answer (4xx, 5xx) to an `htmx` request when it names
  its swap with the header `HX-Reswap` (SFM-15, WAK-40), and show any other error answer in a notice of the page
  that names its status, and its text when it is not HTML, leaving the form as it was; a request sent clears the
  errors of the form that sends it.
- **WEB-107** (deterministic) The filter forms of the debt (DBT-10) and rules (WRL-3) pages must offer the kinds as
  a group of radio choices (`fieldset`), the first "All" with an empty value, the kind of the query checked, "All"
  when the query gives none or an empty one; the domains and the features as selects whose first choice "All" has
  an empty value. The form asks the page again on any change (`hx-trigger="change"`, its URL pushed), and its submit
  button is inside `<noscript>`.
- **WEB-108** (deterministic) The list of the debt and rules pages, in the page and in the fragment of DBT-12 and
  WRL-4, must say how many filters the query gives a non-empty value (`1 active filter`, `2 active filters`) with a
  link that resets them, to the page with no query; with no active filter it shows neither.
- **WEB-125** (deterministic) The features of the domain that gathers what no domain claimed (`uncategorized`),
  their use cases and their business rules must be shown on no page of the last run and linked from none, as the
  Markdown docs leave them out (EDM): no page links to `/domains/uncategorized` nor to an item under it.
- **WEB-127** (deterministic) Every response of the server must carry the header `Content-Security-Policy` with the
  value `default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri
  'none'; form-action 'self'`: the browser loads the scripts, the styles, the images, the fonts and the connections of
  a page from the server alone (inline styles and `data:` images allowed, the diagrams of `mermaid` and the styles
  of `htmx` need them).

The requirements below moved to the spec of their page or to the one form of a section; their ids stay so that
every citation resolves.

- **WEB-4** (deterministic) withdrawn: moved to WHM-3 (`specs/web-home.md`).
- **WEB-6** (deterministic) withdrawn: moved to WIT-9 (`specs/web-items.md`).
- **WEB-7** (deterministic) withdrawn: moved to WIT-10 (`specs/web-items.md`).
- **WEB-9** (deterministic) withdrawn: moved to WHM-9 (`specs/web-home.md`).
- **WEB-15** (deterministic) withdrawn: moved to WIT-1 (`specs/web-items.md`).
- **WEB-16** (deterministic) withdrawn: moved to WIT-2 (`specs/web-items.md`).
- **WEB-17** (deterministic) withdrawn: moved to WIT-3 (`specs/web-items.md`).
- **WEB-18** (deterministic) withdrawn: moved to WIT-11 (`specs/web-items.md`).
- **WEB-19** (deterministic) withdrawn: moved to WIT-4 (`specs/web-items.md`).
- **WEB-20** (deterministic) withdrawn: moved to WIT-12 (`specs/web-items.md`).
- **WEB-21** (deterministic) withdrawn: moved to WIT-13 (`specs/web-items.md`).
- **WEB-22** (deterministic) withdrawn: moved to WIT-14 (`specs/web-items.md`).
- **WEB-23** (deterministic) withdrawn: moved to WIT-15 (`specs/web-items.md`).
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
- **WEB-38** (deterministic) withdrawn: moved to WCD-13 (`specs/web-code.md`).
- **WEB-39** (deterministic) withdrawn: moved to WSR-1 (`specs/web-search.md`).
- **WEB-40** (deterministic) withdrawn: moved to WSR-2 (`specs/web-search.md`).
- **WEB-41** (deterministic) withdrawn: moved to WSR-3 (`specs/web-search.md`).
- **WEB-42** (deterministic) withdrawn: moved to WSR-7 (`specs/web-search.md`).
- **WEB-43** (deterministic) withdrawn: moved to WSR-8 (`specs/web-search.md`).
- **WEB-45** (deterministic) withdrawn: moved to WSR-5 (`specs/web-search.md`).
- **WEB-46** (deterministic) withdrawn: moved to WSR-6 (`specs/web-search.md`).
- **WEB-47** (deterministic) withdrawn: moved to WCD-8 (`specs/web-code.md`).
- **WEB-48** (deterministic) withdrawn: moved to WCD-15 (`specs/web-code.md`).
- **WEB-49** (deterministic) withdrawn: moved to WCD-16 (`specs/web-code.md`).
- **WEB-50** (deterministic) withdrawn: moved to WCD-17 (`specs/web-code.md`).
- **WEB-51** (deterministic) withdrawn: moved to WCD-18 (`specs/web-code.md`).
- **WEB-53** (deterministic) withdrawn: moved to WRL-1 (`specs/web-rules.md`).
- **WEB-54** (deterministic) withdrawn: moved to WRL-2 (`specs/web-rules.md`).
- **WEB-55** (deterministic) withdrawn: moved to WRL-3 (`specs/web-rules.md`).
- **WEB-56** (deterministic) withdrawn: moved to WRL-4 (`specs/web-rules.md`).
- **WEB-57** (deterministic) withdrawn: moved to WAC-1 and WAC-6 (`specs/web-actors.md`).
- **WEB-58** (deterministic) withdrawn: moved to WAC-3, the matrix dropped (WAC-8).
- **WEB-59** (deterministic) withdrawn: moved to WAC-3.
- **WEB-60** (deterministic) withdrawn: moved to WAC-4.
- **WEB-61** (deterministic) withdrawn: moved to WCD-14 (`specs/web-code.md`).
- **WEB-64** (deterministic) withdrawn: moved to WHM-1 (`specs/web-home.md`).
- **WEB-65** (deterministic) withdrawn: moved to WHM-2 (`specs/web-home.md`).
- **WEB-66** (deterministic) withdrawn: moved to WHM-4 (`specs/web-home.md`).
- **WEB-68** (deterministic) withdrawn: moved to WIT-5 (`specs/web-items.md`).
- **WEB-70** (deterministic) withdrawn: moved to WHM-11 (`specs/web-home.md`).
- **WEB-71** (deterministic) withdrawn: moved to WHM-6 (`specs/web-home.md`).
- **WEB-72** (deterministic) withdrawn: moved to WHM-12 (`specs/web-home.md`).
- **WEB-73** (deterministic) withdrawn: moved to WHM-7 (`specs/web-home.md`).
- **WEB-74** (deterministic) withdrawn: moved to WHM-13 (`specs/web-home.md`).
- **WEB-75** (deterministic) withdrawn: moved to WHM-14 (`specs/web-home.md`).
- **WEB-76** (deterministic) withdrawn: moved to WHM-8 (`specs/web-home.md`).
- **WEB-79** (deterministic) withdrawn: moved to WIT-6 (`specs/web-items.md`).
- **WEB-80** (deterministic) withdrawn: moved to WIT-17 (`specs/web-items.md`).
- **WEB-81** (deterministic) withdrawn: moved to SFM-1, SFM-3 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-82** (deterministic) withdrawn: moved to WIT-18 (`specs/web-items.md`).
- **WEB-83** (deterministic) withdrawn: moved to SFM-9 (`specs/section-form.md`), one form to review and edit a section.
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
- **WEB-103** (deterministic) withdrawn: moved to SFM-8 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-104** (deterministic) withdrawn: moved to SFM-8 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-105** (deterministic) withdrawn: moved to SFM-15 (`specs/section-form.md`), one form to review and edit a section.
- **WEB-109** (deterministic) withdrawn: moved to WSR-4 (`specs/web-search.md`).
- **WEB-110** (deterministic) withdrawn: moved to WSR-9 (`specs/web-search.md`).
- **WEB-111** (deterministic) withdrawn: moved to WSR-10 (`specs/web-search.md`).
- **WEB-112** (deterministic) withdrawn: moved to WSR-11 (`specs/web-search.md`).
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
- **WEB-126** (deterministic) withdrawn: moved to WCD-19 (`specs/web-code.md`).

## Scenarios

- **WEB-H1** (happy; WEB-2, WEB-3, WEB-5, WEB-63, WEB-67) Given a repository with a run, when the user runs
  `retrodoc ui --bind 127.0.0.1:0` and opens the URL it prints, then a page shows in its header the name of the
  application and the links grouped under "Read", "Look up" and "Audit", and the tree of the domains and their
  features.
- **WEB-H2** (happy; WEB-77) Given `[output] language = "fr"`, when the reader opens the pages, then their fixed text
  is in French.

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

- (WEB-10, WSR-7) Given a query `<script>`, then the words it names are shown as text.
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

- (WEB-128) Given a page, then its header holds every link of WEB-67 inside three closed menus, the search and "Ask"
  outside them.
- (WEB-129) Given a 40rem window, then the tree is folded until its toggle is opened.
- (WEB-130) Given the design variables, then the border of a control on `--bg` and on `--surface` is at least 3:1.

## Non-goals

- The diagram is drawn by the browser: whether `mermaid` succeeds on an LLM-written diagram is not required, only that
  its source stays in the page.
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
