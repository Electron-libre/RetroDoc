# Crates: render, mcp, web and cli

Detail moved out of `CLAUDE.md`. Overview: `docs/ARCHITECTURE.md` §3, §6 and §9. The read model the
web interface, the MCP server and the CLI read is in `retrodoc-docs`: `docs/crates/docs.md`.

- **retrodoc-render**: writes the Markdown/Mermaid output to the docs dir (`output.docs_dir`). Modules: `markdown/`
  (the entry points, paths and links in `mod.rs`; one file per page: `agent_index.rs`, `domain.rs`, `feature.rs`,
  `use_case.rs`; the tests by topic in `tests/`), `rules.rs`, `doc_links.rs`, `texts.rs`, `plan.rs`. `render()` builds
  the files in memory (deterministic), `plan()` compares them with the disk (created/updated + unified diff,
  a page under `functional/` the run no longer produces is `removed` when it still has the hash recorded in
  `_retrodoc/rendered-pages.json` (`RENDERED_PAGES_PATH`, written by `plan` with the other files), else `stale`:
  reported, never deleted; `specs/docs-pruning.md`), `WritePlan::apply()` writes only what differs, removes the
  `removed` pages and the folders they leave empty.
  `_retrodoc/run-metadata.json` has a timestamp that is ignored when it's the only change, so reruns are no-ops. `functional/llms.txt` (`agent_index`) is the `llms.txt`-style entry point for agents that don't
  run the MCP server: domains and features with links and confidence, how to read them and a pointer to `retrodoc mcp`.
  Its lists and those of the domain and feature pages share one item (`list_item`: link, score with ⚠️ below
  `LOW_CONFIDENCE_THRESHOLD`, name and description on one line; `specs/markdown-render.md`).
  A slug becomes a path segment of `[a-z0-9_-]` (`segment`, also the guard against `..`); two items whose slugs fold
  into one path fail the render (`RenderError::PathCollision`) rather than one page overwriting the other.
  The CLI drops generated docs (`functional/`, `_retrodoc/`) from the ingested existing docs.
  The CLI (`commands::docs::publish`, behind `render` and `generate`) renders the sections of the read model
  (`GeneratedDocs::load_with_edits`, the edits of `.retrodoc/edits.json` loaded first, failing when they can't be
  read, `specs/section-edit.md` SED-30 to SED-32) and writes as `coverage-report.md` the debt report `report` prints,
  both from `commands::docs::debt_report` over `GeneratedDocs::debt_report` (SED-39): the
  render crate never sees an edit, only an `EditMark` per edited section (`edit_marks.rs`: the fields it changes, its
  author, its date, keyed by `ItemRef`), which writes `**Human edit** name *by A, <date>*` on the line under the
  heading of its page (SED-38), in the words the web page reads from the same `Texts` (`human_edit`,
  `edited_fields`, `edited_by`); a file of edits that can't be read fails the command before any doc is written,
  and `generate` before its first LLM call.
  The fixed text of the pages (headings, labels, notes, `llms.txt`, `rules.md`) comes from a `Texts` table
  (`texts.rs`, `specs/docs-language.md` DLG-7): `Texts::ENGLISH` and `Texts::FRENCH`, picked by `Texts::for_tag` from
  `OutputConfig::language_tag`, English for any language with no table; paths and anchors don't change with it.
  `render` and `render_with_rules` write English, `render_with_docs` takes the table.
  The rules the web interface shares with the pages are public: `Texts` (`technical_heading` / `technical_note`,
  `kind` for a rule's kind), `anchor` (a heading's anchor), `source_ref_label` (cited lines, `path:start-end`, the lower line first through `SourceRef::lines`, which the MCP answers and the web links read too), `DocLinks::of`.
  `render_with_docs` (`doc_links.rs`, `specs/docs-reconciliation.md`) adds, from the reconciliation of the debt report (`DocLinks`, built by the CLI's `doc_links`), an "Existing documentation" section to the page of each domain, feature and use case that a doc section documents or contradicts (relative link from the page to the doc file, anchor of the heading, `⚠️ states otherwise: …` for a contradiction), and an `Existing doc:` line under a rule on the feature and use case pages (not for a rule that cites the section in its evidence already). No link: the files of `render_with_rules`.
  What is not the core of the business is set apart (`issues/done/technical_and_back_office_use_cases.md`): on a feature page, the use cases for which `UseCase::is_technical` holds (the feature is `back_office`, business language under 0.8 or confidence under 0.6; a score not computed yet is no reason) go under "Administration and technical" after the business ones; a `back_office` feature (set by the features pass) is listed under that heading in its domain page and in `llms.txt`, not among the features. Nothing is dropped: the pages and the cache keep them all. The MCP answers keep everything and mark it: `get_feature` and `get_use_case` say so, and a list or a search result carries `[administration/technical]` (no change of ranking). The debt report says how many use cases and back-office features are set apart. The features the features pass marked technical are not set apart but left out (`features-set-aside.yaml`, never in `features.yaml`): `generate` and `report` list them per domain under "Technical features set aside". A domain no feature belongs to (named for entities alone, or with every feature set aside) gets no page, no entry in `llms.txt`, the MCP server and the web interface, and is not reconciled with the project docs (`DomainMap::published`, used by `domain_models` and the reconciliation items; `specs/featureless-domains.md`); the debt report lists it under "Domains with no feature" with the number of its features set aside.
- **retrodoc-mcp** (`server.rs`): the read-only, LLM-free MCP server for LLM agents (see `issues/done/mcp_server.md`,
  ADR 0016): it puts the seven read-only tools of `retrodoc-docs` (`catalog.rs`, `Docs`) behind the `rmcp` SDK over
  stdio (`serve_stdio`), each call answered with the edits saved at that call (`edits::Live`), `read_source` and
  `git_log` run in `spawn_blocking`; tested end to end
  with an `rmcp` client over an in-memory pipe, on the fixtures `retrodoc-docs` gives under its `testing` feature.
  What the tools answer lives in `retrodoc-docs` (`docs/crates/docs.md`).
- **retrodoc-web** (`lib.rs` the router and `serve`, `view.rs` what the pages show as plain data, `pages.rs` the
  handlers and their `askama` templates under `templates/` (those of `/actors` and `/actors/{id}` in `actor_pages.rs`), `assets.rs` the vendored `htmx`, `mermaid`, the stylesheet and the logos of
  `assets/`, embedded in the binary and served under `/assets/`, cached an hour; `mermaid` is stored gzipped,
  `mermaid-<version>.min.js.gz` (5.5 MB plain), served with `Content-Encoding: gzip` (406 to a client whose `Accept-Encoding` does not name gzip) and
  cached as immutable under its versioned name; `base.html` turns off the indicator styles `htmx` would inject, the
  stylesheet draws `.indicator`, which every form `htmx` sends holds and shows while its request runs, the forms that
  write also disabling their buttons, WEB-102): the local web interface of ADR 0039
  (`specs/web-ui.md`, and the `specs/web-*.md` of its pages). The docs are loaded once into `GeneratedDocs` (`None` before a first `generate`: the home page
  says to run it), and the tree built once, the whole `Site` rebuilt at the first request after the edits of
  `.retrodoc/edits.json` changed (`LiveSite`, a `FromRef` state over `edits::Live`, so the handlers keep their
  `State<Arc<Site>>`; SED-27); every page shares the layout of `base.html` (`view::Shell`: the name of the
  application in the header, after the RetroDoc logo and the name "RetroDoc", and the title, the RetroDoc logo as the icon of the page, the tree of domains, features and use cases, linked to
  `/domains/{domain}[/{feature}[/{use_case}]]`, and the footer crediting Meta Lambda with its logo); the stylesheet follows the colour
  charter of the meta-lambda.com site (its `CHARTE.md`: dark surfaces, gold as the one accent, kept rare; red and green
  only for failure and success, so the low-confidence and stale badges are gold) and builds one set of components (buttons primary, `secondary`, `quiet`; `.field` with its `.field-label` and `.hint`; tables, badges, cards, `.empty`; the macro `filter_fields` of the debt and rules filters: a `view::Filter` with `chips` as a group of radio chips, else a select, "All" first) on the design variables of `:root`, stacking the tree above the content on a narrow screen (`docs/dev/web-ui.md`), and `diagrams.js` writes the same
  colours into the `base` theme of `mermaid` (written, not read from the stylesheet: an older cached one would leave
  them empty); the `Project` that `retrodoc ui` passes to `serve` (then `router`) names the
  application (`ProjectConfig::name_or_directory`: `[project] name` of `retrodoc.toml`, else the repository's
  directory), carries the purpose and the users of the saved product brief (`commands::brief::saved`: one that can't be read is warned of) and the `lang` of the pages (`Project::lang_of`: `en` with no `[output] language`, the tag of the language, found from its native name or a regional tag too (`OutputConfig::language_tag`, `specs/docs-language.md` DLG-9), none for a language with no tag), which picks the table of their fixed text (`texts.rs`, `WebTexts::ENGLISH` / `WebTexts::FRENCH`, the words shared with the Markdown docs from `retrodoc_render::Texts`; every template gets it as `t`, the macros of `macros.html` read it too; the views keep the kinds of a rule, an evidence or a citer as enums and the template names them, the builders made once or per request (`maps`, `actors_page`, `rules_page`, `code_page`) take the table; the refusals of a cited file are worded by `WebTexts::refusal`, the MCP's own sentence in English; `specs/web-ui.md` WEB-77, WEB-78); a request whose `Host` is a name other than
  `localhost` is refused with 403 (DNS rebinding: an IP address can't be rebound); every response, a refused one
  included, carries the `Content-Security-Policy` of `CONTENT_POLICY` (`content_policy`, the outermost layer): the
  browser loads nothing but from the server, inline styles and `data:` images aside (WEB-127); the home page, headed by the name
  and that purpose, shows a primary button to the debt page with its count of items, to the map page with none, and none with no domain
  (`pages::MainAction`, WHM-5), the users of the brief, a "Start here" section (`Site::start_links`: the pages of
  `WebTexts::reference_pages`, each with what it holds and its count; the header of every page groups the same pages
  under "Read" and "Look up", `Shell::read` and `Shell::look_up`, with what each holds as the title of its link), then the domains as cards (with no domain, as on the map page, why and the commands `retrodoc scan` then `retrodoc generate`, WHM-10) with their confidence (flagged low
  under `LOW_CONFIDENCE_THRESHOLD`), a stale badge when a file their features cite changed since the run
  (`Freshness::stale`, read in `spawn_blocking` at each request), and their counts of features and use cases. The pages of a domain, a feature and a use case show, before the review, the human edit of their section when it has one (`edit.rs`, `edit.html`: the fields it changes, its author and its date, why it is outdated when it is, `OutdatedView::of_edit`, and then the text the last run generated for each of those fields, `retrodoc_docs::edits::generated`, folded in a `<details>` unless the edit is outdated; WIT-7, WIT-22), and the review of their section, its status as a badge under the heading (`review_bar.html`) and in full atop its form (`review.rs`: the status as a badge, the comment, the author and the date, why the review is outdated when it is (`retrodoc_docs::reviews::outdated`, `OutdatedView`), or the error of a `reviews.json` that can't be read), and their rows in the lists of the home, domain and feature pages the badge of its status, with an "outdated" badge beside it when it is (`ReviewBadge`), and an "edited" mark when the section holds a human edit that changes a field (`edit::is_edited`, WIT-23); the reviews are read from `.retrodoc/reviews.json` (`retrodoc_docs::reviews`) at each request, in `spawn_blocking`, so a review saved while the server runs shows without a restart (`specs/web-items.md` WIT-6, WIT-17 to WIT-21). The review shows above one form of the section (`section_form.rs`, `section_form.html`, `specs/section-form.md`), held at the end of the page in `aside#review`, a panel shown only while the address targets `#review` (CSS `:target`, a close link to `#`; SFM-19): the status as radio chips (`ReviewView::options`), a hint under them saying what each status means for the section as saved (`ReviewTexts::status_hint`, SFM-18, ADR 0058), and the comment, then the name, the description and, for a use case, the narrative, filled with the text shown (`edit_form::EditFormView`, `retrodoc_docs::edits::fields_in` over `GeneratedDocs::sections`) and folded in `details.text-fields`, unfolded when the review is `wrong` or a save was refused (`ReviewView::unfolds`) and by `forms.js` when "wrong" or "validated" is chosen (SFM-2). It posts to the URL of the page (not a route of its own: a static segment would shadow a feature or a use case of that slug), checked against the run (`review::Place::in_docs`: a feature in its domain, a use case in its feature; else 404); `section_form::edit_change` reads what the save does to the edit: the button "back to the generated text" (`action=revert`) removes it, fields sent as the page shows them (or not sent) keep it, an outdated one included, unless the checkbox `confirm` the form of an outdated edit holds is checked (`edit_form::is_outdated`, SFM-17), else the fields cleaned, one sent as the page showed it taken as the docs show it now (an edit another page saved since kept) (trimmed, the carriage returns of the line ends dropped) and left out when empty or equal to the generated text (`fields_in` over `GeneratedDocs::generated`), none removing it, written confirmed (`EditChange::Confirm`) when an outdated edit is; `retrodoc_docs::corrections::save` then writes the edit and the review, a status recording it, none removing it, fingerprinted on the section with that edit (SFM-3, SFM-4). A status outside the four, or a narrative sent for a domain or a feature, is a 400, a `reviews.json` or an `edits.json` that can't be read a 500, both files left as they were; a save answers `htmx` with `HX-Redirect` to the page followed by `?saved=1#review` and a `303` to the same URL otherwise, the page then saying in the form that it was saved (`AfterSave` of `pages.rs`, not over reviews that can't be read, SFM-8; `forms.js` then drops the parameter from the address bar); a refusal or a failure answers `htmx` with the review as it is saved and the form as sent, the error above its buttons (`ReviewView::refused`, `EditFormView::sent`, answered by `pages::form_answer` with `HX-Reswap`, SFM-15). Every request but a `GET` or a `HEAD` is refused with 403 unless its `Origin`, else its `Referer`, is `http://` and its `Host` (`refuse_cross_site`: a form of another site would save a review in the user's name; WEB-84). Under the heading of these pages, `review_bar.html` links to the form (`#review`, SFM-6) beside the status of the review, and `m::section_actions` does on each debt item of a section (SFM-7). The form of a use case holds a preview of its narrative, rendered as the page renders it (`narrative_html`) and asked again as it is typed by a `POST` to `/preview` followed by the URL of the page (`edit_form::preview`: the narrative sent, rendered as the narrative of that use case without the layout of a page, nothing read nor written, 404 for a use case the run lacks; WIT-24, WIT-25); the button "back to the generated text" asks for a confirmation first, its question in `data-confirm`, read by `forms.js` on `htmx:confirm` from the button that submits the form (`htmx` reads no `hx-confirm` of it; SFM-5); the text the last run generated for an edited narrative is rendered as the page renders it (WIT-8). `assets/forms.js`, loaded by `base.html`, swaps an error answer to `htmx` that names its swap with `HX-Reswap` (the forms again, the request left failed so a form that resets on success keeps its input), shows any other in the `#page-error` notice at the top of the page, its status, and its text unless it is HTML, and clears the errors of a form at each send (WEB-106); the fixed reasons of a refusal are `WebTexts::errors`, in the language of the interface, the errors of a store in English. The page of a domain (`view::domain_page`, `domain.html`) shows the
  sections of its Markdown page in the same order, with a breadcrumb; the back-office features under
  `Texts::technical_heading`, the existing docs as links to `/docs/<path>#<anchor>` (the path percent-encoded, `retrodoc_render::anchor`)
  with what a contradicting one states otherwise. The page of a feature (`view::feature_page`, `feature.html`) does
  the same for its Markdown page (the use cases `UseCase::is_technical` sets apart under the same heading, the rules
  with their evidence and doc links, the source files) and adds its entry points, a back-office badge and the stale
  files (read in `spawn_blocking`, like the home page); a feature asked under another domain is not found. The page of a use case (`view::use_case_page`, `use_case.html`)
  follows its Markdown page too: the narrative first, rendered from Markdown by the rules of a collected doc (`collected::narrative_html`, WIT-8), its headings two levels down with no anchor (WIT-26), a relative link resolved from the Markdown page of the use case (`retrodoc_render::use_case_path` under the docs dir) to the page of the collected doc there, else shown as its text alone (`collected::NarrativeLinks`, WIT-27), flagged unbacked when `narrative_check` is 0 (the rule of the
  debt report), the steps and the diagram folded under "Technical details", or in the open without a narrative; the
  stale files are those its steps cite; it ends on links to the previous and the next use case of its feature, in
  the order of the run. Only a page with a diagram loads `mermaid` and `diagrams.js` (the
  `scripts` block of `base.html`), which draw the `<pre class="mermaid">`; the source stays readable under it. The `DocLinks` come
  from `retrodoc ui` (`commands::docs::item_doc_links`, from the reconciliation `GeneratedDocs::reconciled` made of the saved
  artifacts with the project docs and the saved judgements, once at start, no LLM call) through `router(docs, links, collected)`; an unknown slug answers the 404 page. The shared
  pieces of the templates (score badge, breadcrumb, lists, existing docs) are the macros of `macros.html`. The
  templates escape every text of the docs (LLM output). The page of a cited file, `/code/{*path}` (`code::code_page`, `code.html`),
  reads it through a `SourceAccess` over the cited files and the files of the debt
  (`GeneratedDocs::source_access_with_debt`, `Uncovered::paths`; the MCP tools keep `GeneratedDocs::source_access`,
  the cited files only; the same refusals and windows as `read_source`):
  `?lines=<start>[-<end>]` shows 10 lines around the cited ones and marks them (rows `id="L<n>"`), `?from=<line>` the
  window from a line (the "Next lines" link, `code::Asked`); a path no doc cites and the debt does not list, or not plain, is the 404 page with
  nothing read, any other refusal (a cited range past the end included) a page that says why; then the last 10 commits
  (`SourceAccess::commits`), the features, use cases and rules citing it (`code::citations`, also behind the counts of
  the files page; a rule linked to its `#rule-<slug>` item), and the stale badge. The cited lines of the
  steps, the source files of a feature and the code evidence of a rule link to it (`view::code_href`). The files page,
  `/files` (`files::files_page`, `files.html`, linked from the header of every page), lays out as a tree the paths of the
  files `source-hashes.json` recorded (`Freshness::recorded_paths`), of the cited ones and of those the debt lists, built
  once in `Site::new`: a directory with its files cited out of its files, a file with the features, use cases and rules
  citing it and a link to its page, or `not cited`, linked only when the debt lists it. The page of a collected doc, `/docs/{*path}` (`collected::collected_page`, `collected.html`), renders
  one of the docs `retrodoc ui` collected (`project_docs`, the generated ones left out; served with no run too) with
  `pulldown-cmark`: its raw HTML shown as text, a link or an image of a scheme other than `http`, `https` or `mailto`
  reduced to its text, a remote image (`http`, `https`, or `//` the scheme of the page) shown as a link with its alt
  text, or its alt text alone inside a link, so no page fetches anything outside the machine (WCD-19; the same
  render serves the narratives and the answers of the ask page), each heading with the `id` that `anchor` gives its first line without the `#` (the heading the
  doc sections name, so the `/docs/<path>#<anchor>` links land on it). The glossary page, `/glossary`
  (`glossary::glossary_page`, `glossary.html`, linked from the header of every page, built once in `Site::new`), lists
  the concepts of `Glossary::merged_entities` sorted by name ignoring case, each under a heading whose `id` is
  `anchor` of its name, with its definition and the use cases that use it: one of their steps cites a file the concept
  was read from, or a rule of their feature that applies to them names it. Every page has a search box in its header
  (`base.html`, a GET form to `/search`; while it is typed, its box asks `/search` with `htmx` 300 ms after the last change, `hx-sync` replacing a request still running, and swaps the hits panel into `#search-panel` under the box; the box is a combobox over the panel, and `assets/search.js` gives `/` to focus it from any page, the arrows, Enter and Escape); `/search?q=`
  (`search::search_page`, `search.html`) asks `GeneratedDocs::index` with `retrodoc_docs::search::SEARCH_LIMIT` (also the
  default `--limit` of `retrodoc search`, so both list the same hits) and groups the hits by kind (domain, feature, use
  case, rule, concept, collected doc), each linked to its page (a rule to `#rule-<slug>` on its feature page, a concept
  to its anchor of the glossary), or gives the not-documented answer with the left-out count and the unknown words; a
  request with `HX-Request` gets the hits panel alone (`search_panel.html`: the same hits as one list, each with its
  kind, then a link to the full page; an empty answer under `search::PANEL_MIN_CHARS` characters), unless it is an `htmx` history restore
  (`HX-History-Restore-Request`, which swaps the whole body; `pages::fragment_or_page`, `Vary` naming both). The rules page, `/rules`
  (`rules::rules_page`, `rules.html`, linked from the header of every page), lists every rule in the order of the run
  with its evidence and a link to its `#rule-<slug>` item (`view::rule_href`), kept by `?kind=` (the artifact name of the kind),
  `?domain=` and `?feature=` (`rules::RuleFilter`, an empty value asks nothing; a rule whose feature is not in the run
  matches no domain nor feature); its form, submitted by `htmx` on change (its button left to `<noscript>`), swaps
  `rules_list.html` into `#rule-list` the same way, the list heading with the count of the active filters and a link
  that resets them (`view::active_filters`, the `active_filters` macro), refreshed with it. The debt page, `/debt` (`debt::debt_page`, `debt.html`, under the "Audit" group of the header and
  counted in "Start here"; `specs/debt-view.md`), lists the items of `retrodoc_docs::debt::debt` (the stale ones judged
  at each request, off the async workers, with the reviews read then: a `reviews.json` that can't be read is said, and
  the debt listed as if no section was reviewed), highest priority first, each row in one layout (DBT-40: its kind, its section, feature and domain, its priority, its one action, then its score or reason on a line of its own) with its priority on a `<meter>` whose end is the highest priority of the run and its parts folded under it (`debt::PriorityView`, DBT-27: weight,
  weakness, commits, entry points; the page says when the git history could not be read), its kind, the names of its section, feature and domain, its score
  or its reasons and a link to its page, an item marked wrong or to review with why its review is outdated, an outdated edit with why (the
  `outdated` macro of `macros.html`, `review::OutdatedView`, `OutdatedView::of_edit` saying "since the edit"), a doc item with its kind or the sections that contradict it
  (linked to `/docs/`), a folder with its files or entry points folded under it (linked to `/code/`), an item of a domain, a feature or a use case of the run with the one action of its page, "Review" (`DebtRow::actions`, `m::section_actions` labelled with the name of the section, SFM-7), an item with a page and no form (a rule) "Open", a link to it, kept by
  `?kind=` and `?domain=` (`debt::DebtFilter`; a folder has no domain; the form offers only the kinds the run has, each with its count, and the one asked, DBT-10); then, under "Fixed" (`#debt-fixed`, shown
  only when the filters keep one; `specs/debt-fixed.md`), the sections a human settled (`DebtList::fixed`,
  `debt::FixedRow`): the verdict badge, the link, the comment, the author and date of the review, the edit saved after
  it, the kinds it took out, kept by the same filters (`DebtFilter::keeps_fixed`: its domain, a kind it took out) and
  counted nowhere; its form swaps `debt_list.html` into `#debt-list` like the rules page. The audit page, `/audit` (`audit::audit_page`, `audit.html`,
  under the "Audit" group of the header, not in "Start here"; `specs/audit-dashboard.md`), shows the figures of
  `retrodoc_docs::audit::audit`, built at each request off the async workers with the reviews read then (a
  `reviews.json` that can't be read is said in place of the share reviewed), a line naming the command that produces
  each missing one, the heatmap as a table whose cells link to `/debt?kind=&domain=`, shaded by the classes
  `level-0` to `level-4` of the stylesheet (one gold ramp checked with the dataviz validator, the count written in each
  cell), and, between the figures and the heatmap, the trends of the snapshots `Site::new` loads (`trends::trends`, AUD-11 to AUD-15): a table of the
  overall figures and one of the debt per kind, newest first, a figure worse than in the run before marked `▼`, and
  above them one SVG line chart per score drawn in the template (no client script; the gold `--gold-chart` checked with
  the dataviz validator), none with fewer than two runs. The history page, `/history` (`history::history_page`, `history.html`, in the "Audit" group of the header;
  `specs/history-page.md`), lists the snapshots `Site::new` loads once and compares two of them, the newest two
  unless `?from=` and `?to=` name others, each section of `retrodoc_docs::history::diff` linked to its page when the
  docs served hold it; with two runs or more the table of the runs is the comparison form (a `from` and a `to` radio
  per run, a link that swaps them, `Compared::swap`), sent by `htmx` on change and answered with
  `history_body.html` alone, swapped into `#history-body`; each radio has an id, so `htmx` gives the focus back to it. The actors page, `/actors` (`actors::actors_page`, `actors.html`, linked from the header of
  every page, built once in `Site::new`; `specs/web-actors.md`), is an index of the actors, human then system, each with the
  number of use cases it starts and of the others it takes part in, each a link to the page of the actor,
  `/actors/{id}` (`ActorsPage::actor`, `actor.html`; the id `actor-<slug>` or `system-<slug>` of WAC-7, also the id of its
  entry in the index, so a former `/actors#actor-<slug>` lands on it): the actors are grouped by their exact name (a primary
  actor no step names counts as human and starts its use cases in the human group of its name); the page of an actor
  gives its domains with their counts of features and use cases, under each its features with what it starts and takes
  part in there, the use cases folded under each feature (`<details>`), those it starts first and marked (`starts`), then
  the permission rules that apply to them. No table: a matrix of the features was mostly empty on an application of real
  size, and a single page of every actor ran to 13 screens on one with 43 features. The map page, `/map`
  (`map.html`, linked from the header of every page; `map::maps` builds it and the map of each domain once in
  `Site::new`, the concepts of each use case read once), keeps the source of
  a `mermaid` flowchart, a node per domain with its counts and an edge per pair of domains whose use cases use the
  same concepts (`glossary::uses`, the rule of the glossary page), labelled with the first three; each label is
  quoted, its `#` written `#35;` and its `"` `#quot;`. Beside it, the same domains as a list of links (`.map-links`), each carrying the
  id of its node as `data-node`: `diagrams.js` makes each drawn node open its link, since `securityLevel: "strict"`
  refuses the `click` of a source. The map of a domain, `/map/{domain}` (`Maps::domain`, `domain_map.html`,
  linked from the page of the domain), draws its features with their use case counts, the humans of their use cases
  (a primary actor counts as one unless the steps of the run name it a system only, as on the actors page) with an edge to each feature, solid when the actor starts one of its use cases and
  dotted when it only takes part in one, and the concepts each feature uses; its list gives each feature with its
  actors, each linked to the page of the actor (`ActorsPage::human_href`, WAC-5), and its concepts, under the
  same `data-node` rule. The ask page (`ask.rs`, `specs/web-ask.md`, ADR 0048) is routed
  only when `router_with` gets an `Asking` (the provider and the rounds of the agent): `/ask` and its `POST` answer a
  question with the `retrodoc_agent::Conversation` of the browser session (the cookie `retrodoc_ask`, 128 random bits
  of `getrandom`, the sessions in memory, `MAX_SESSIONS` of them, the least recently used dropped (one running a question only when all do), each keeping its
  last `MAX_EXCHANGES` for the page, only a question starting one; a question numbered in its session runs in a
  task of its own (`run`, ADR 0049), out of the lock of the sessions, so the page is served while the model answers,
  and runs to its end whether a tab follows it or not, a second question of the session refused with 409 until the
  first ends (a refusal answers `htmx` with the error alone, `HX-Retarget` to the `#ask-error` slot of the form, WAK-40) (`Free::keep` keeps its exchange and frees the session, which it starts again under its id when it was
  pushed out meanwhile; dropped before, a panic or the shutdown, `Free` keeps an exchange saying the question
  stopped), `serve` waiting at its end for the questions still running
  (`InFlight`), so their calls are in the recap; `POST /ask/reset` starts the session over, a question still running
  then kept nowhere; the header links to `/ask`, `Shell::ask`), over a `Docs` made once per `Site` (rebuilt with the human edits), the answer rendered by the Markdown renderer of the collected docs (`collected::markdown_html`) and
  its sources linked by `source_link`; `htmx` gets at once the running exchange alone (`running.html`), added after
  the former ones, else a `303` to `/ask` once the question ends. The task tells the `Progress` of the question (a
  `tokio::sync::watch`) each step the agent's observer gets (`Conversation::ask_observed`), then its exchange; the
  running exchange follows it with the SSE extension of `htmx` (`assets/htmx-ext-sse.min.js`):
  `/ask/questions/{n}/events` replays the steps from the first (`step.html`), then the exchange (`exchange.html`, its
  steps under a `<details>`), then ends, a comment every 15 s keeping it alive, and `/ask/questions/{n}` waits for
  the end and gives the exchange, the fallback of a stream that fails (`assets/ask.js`, on `htmx:sseError`, closes the
  stream at its first error, so the extension does not connect it again, and asks once the `data-fallback` of the
  running exchange); both answer 404 for a question not of the session of the
  cookie. The button of the form stays disabled while a running exchange is on the page, and the form resets once
  its question is sent (`assets/ask.js`, on `htmx:afterSettle` and `htmx:afterRequest`: no `hx-on` attribute, which
  `htmx` compiles with `new Function` and the policy of WEB-127 blocks). The settling of a section (`ask/settle.rs`, `specs/section-settle.md`, ADR 0057) shares the
  sessions with the pages through `ask::Probe`, the second field of `LiveSite`, empty without `--ask`: the review
  of a section page (and the form a refused save answers) gets the button of `Probe::settle_button`, a `form.settle`
  under the form of the section that asks a confirmation when the session holds an exchange or a running question;
  `POST /ask/settle` (`kind`, `id`) refuses another kind (400), a section the run lacks (404) or a running question
  (409), its reason as plain text that `forms.js` shows in `#page-error` (the section page has no `#ask-error`), else builds the first message off the async threads (`Disputed::message`, the contradictions taken from the
  reconciliation of the docs by the kind and the label of the item), empties the session, gives it
  `Conversation::settling` and runs the question as any (`launch`; `Running::message` is sent, `Running::question`,
  "Help me settle “name”.", shown), answering at once with `HX-Redirect` or a `303` to `/ask`, which names the section
  (`SettledView`) while the conversation of the session settles it. An answer that ends on a proposal keeps, with its
  exchange, the link to the form of its section (`settle::proposal_href`, `<page>?proposal=<n>#review`), and
  `exchange.html` shows it (`ProposalView`: the status, the comment, its evidence rendered from Markdown and folded under it, the corrected fields, "Fill the form"); the page
  of a section asked with `?proposal=<n>` goes through `Probe::form`, which also gives the button: an exchange `<n>` of
  the session of the cookie proposing for that section fills the form (`ReviewView::selected`, `draft` (the comment alone, not its evidence), `proposed`
  for its notice; the fields of `EditFormView` it gives, unfolded by `sent` only when it gives one, the preview
  rendered from the proposed narrative, `EditFormView::proposed`), anything else leaves the form as it
  is; nothing is written until the form is saved. Each question of a settling that ends logs one line on stdout
  (`settle::log_usage`, called by `Free::keep` also when the session was reset or dropped meanwhile, STL-17): the section, the number of the question in the settling
  (from `Running::settling_from`, the number of its first question), its rounds, tool calls, LLM calls and tokens, the proposed status
  or `none`, and the sums of the settling (`Running::spent_before`, the calls of the session before the question, emptied when
  the settling starts, plus its own; a session started again keeps them as its `spent`), then a second line of its
  tool calls in order, each tool with what it reads, or `none` (`settle::tools_line`, STL-19), then, for a question
  that answered, a third of the calls of `propose_verdict` refused in order, each with its status, the length of its
  comment and its error, or `none` (`settle::refusals_line` over `Answer::refusals`, STL-20); a measure reads them
  from the log of `ui`. `assets/ask.js`, loaded by `ask.html`, makes the form a composer: Enter sends (through
  `requestSubmit`, so `htmx` sends it), Shift+Enter, a running input method composition or a touch device
  (`pointer: coarse`, whose keyboard has no Shift+Enter) does not; the field grows
  with its text (`field-sizing: content` in `style.css`, the script's fallback elsewhere, capped at 12 lines); once a
  running exchange is replaced, it scrolls the exchange into view and gives the field the focus back unless the
  focus is in another field, and it shows
  the start-over form, `hidden` on a page with no exchange (WAK-41, WAK-42, WAK-45, WAK-46). A page with no exchange nor question running suggests questions (`ask::suggestions`: `AskTexts::purpose_question`, then `AskTexts::domain_question` for the first 3 domains of the run, none with no docs, WAK-43), buttons rendered `hidden` that `ask.js` shows, whose `data-question` `ask.js` puts in the field without sending it, and drops once an exchange shows (WAK-44). A failed call is an exchange showing the error, the turn not kept. Each question is asked through a
  `UsageProvider` of its own around the provider of the pass `ask` (which still counts for the recap of `ui`), and
  its exchange shows the `CallTotals` of the question and of the session since it started or was reset
  (`Session::spent`), with the calls whose server sent no usage counted apart (`AskTexts::cost`). Tests:
  `tests/pages.rs` (home, tree, assets, `Host`), `tests/item_pages.rs` (the item pages), `tests/code_page.rs` (the
  page of a cited file, over a git repo), `tests/files_page.rs`, `tests/doc_pages.rs`, `tests/glossary_page.rs`, `tests/rules_page.rs`, `tests/actors_page.rs`, `tests/map_page.rs`, `tests/search_page.rs` and `tests/ask_page.rs` (the fake provider of the tests) ask the router without a socket (`tower::ServiceExt::oneshot`) over artifacts
  saved in a temp dir. To update `htmx`, replace `assets/htmx.min.js` and the version in `assets.rs` (the same for
  its SSE extension, `assets/htmx-ext-sse.min.js`); to update `mermaid`, gzip
  (`gzip -9 -n`) the `dist/mermaid.min.js` of its npm package (checked against the package integrity) into
  `assets/mermaid-<version>.min.js.gz` and change `MERMAID` and the file name in `assets.rs`. The logo of the credit is `static/assets/img/logo-mark.svg` of the
  meta-lambda.com site, copied as is; `retrodoc.svg` is `docs/logo/retrodoc.svg`, copied as is (redrawn there first).
- **retrodoc-cli**: `clap` subcommands (`init`, `scan`, `generate`, `render`, `report`, `roles`, `brief`, `glossary`,
  `entry-points`, `business-read`, `actors`, `surface`, `benchmark`, `benchmark-table`, `ask`, `chat`, `search`, `feedback`, `mcp`, `ui`). `feedback` (`commands/feedback.rs`, `specs/feedback-export.md`) refuses an output over `reviews.json`, `edits.json` or a file of the cache, loads the edits and the reviews (failing on a file it can't read, before any write) and the docs with those edits (failing with no `generate`), writes `retrodoc_docs::feedback::feedback` as indented JSON to `.retrodoc/feedback.json` or `--output` (written aside then renamed), prints it, then warns under `--comments` that the comments can name the application; no LLM call. `ask` (`commands/ask.rs`, `specs/ask.md`) loads the docs as `search` does (failing before any call without a `generate`), opens the provider of the pass `ask` (`[llm.passes.ask]` over `[llm]`, kept out of `[output] language`: it answers in the language of the question), runs `retrodoc_agent::ask` within that pass (its calls counted in the recap and `usage.json`, its only write) and prints `Answer::render`. `chat` (`commands/chat.rs`, `specs/chat.md`) does the same setup, then reads the standard input line by line (a thread of its own feeding a channel, so an interrupt does not wait for a pending read; a byte that is not UTF-8 replaced), skips a blank line, ends at `exit` or `quit` in any case, the end of the input or Ctrl-C (the recap still printed, CHT-10), and asks each line to one `retrodoc_agent::Conversation` within the pass `ask`, printing `Answer::render`, or the error of a failed question before reading the next (CHT-8), the chat ending instead on a refusal of the token cap (`LlmError::ends_the_capped_command`, CAP-9). `generate` runs the whole pipeline then writes the docs, after printing the estimate of its calls and tokens (`generate/estimate.rs`, `specs/run-estimate.md`: the LLM passes of the path the run takes as it tracks them (`TRACKED_PASSES`: `contexts` on its path only, `business-files` and `domains` on the surface path only, EST-11), `business-read` before the glossary although it has no provider of its own; the source files with the languages a saved `roles.yaml` promotes, within the budget on the contexts path only, those changed since `source-hashes.json`, the saved artifacts of the fixed passes `--force` keeps, the passes turned off (`passes_off`, whose providers are not opened either), the units the reviews `wrong` not yet answered ask again with the use cases saved for their features (none with `--force`, `ReviewedUnits::pending`, EST-12, EST-13), given to `retrodoc_pipeline::estimate`; `--estimate` reads the corrections as `generate` does (an unreadable `edits.json` refused, EST-14), prints the estimate and stops before the API key and any write, and is neither counted nor snapshotted) (`--dry-run` previews, `--force`
  ignores caches, `--no-confidence` / `--confidence-sample N` / `--max-files N` bound the cost, see the pipeline bullet; `--token-cap N` (also on `ask`, `chat`, `ui`, `TokenCap` of `main.rs`, set on the `UsageTracker` before the command; else `llm.token_cap`, `usage::apply_cap` when the providers open) caps the tokens, `generate/cap.rs` refusing a run whose estimate passes it at its low bound (before `--force` removes the results of the passes, `force::clear_caches` running after it) and naming, on an error of the cap, the pass stopped in and the estimated passes not reached, `specs/token-cap.md`; it refuses a cache of an older format without `--force` and of a later or unreadable one always, before any write, CFV-4, CFV-5; after the edits check, with `--force` it moves the files of an older one, the run history left, to `.retrodoc/cache-format-<found>/` and names the hand-editable files moved, `cache_format::set_aside_older`, CFV-13; after the edits check, it records the format of the cache, `cache_format::record`, before any artifact, CFV-6); `render` writes/previews the docs from the cached artifacts (no LLM call); `render`, `report`, `ui`, `mcp`, `search`, `ask`, `chat`, `scan` and `benchmark` refuse a cache of another format with the command to run (`specs/cache-format.md`, CFV-14 for the last two); `report` prints
  the debt report (no LLM call), the one `render` writes as `coverage-report.md` (SED-39), with the sections `reviews.json` marks wrong, as the debt view lists them (`retrodoc_docs::debt::reviewed` into `DebtReport::marked_wrong`), each with why its review is outdated (`OutdatedReview`); `business-files [--force]` locates where the business lives (`business-files.yaml`); `contexts [--force]` maps the bounded contexts (`contexts.yaml`, ADR 0029, needs `roles`; `generate` with `domains_from = "contexts"` documents them a slice at a time, `--context a,b` and `--max-files N` choose the slice); `brief [--force] [--signals]` locates the schema and translations (`signal-sources.yaml`), then writes and prints the product brief with where each claim comes from (`--signals`: only how much evidence there is per kind and the sample size, no LLM call); `roles`, `glossary`, `entry-points`, `actors` and `surface` are the standalone phase 7 commands above (`scan`, `roles` and `generate` count as source the files of the languages a saved `roles.yaml` names, `roles::promote_sources`, and say how many, and which extensions of templates, markup, stylesheets or data they left out); `benchmark --reference <file> [--matches <file>] [--judge | --saved-judge [--second-call]] [--out <json>]` prints the figures of the last run and its recall/precision against a hand-written reference (a kind the judge left unjudged printed as such, a saved judgement without the judge's second call said so and its report stamped scoring version 4, `--second-call` making only that call (an LLM call), the judge's pairs not audited by hand counted; no LLM call but the judge's; `--judge` asks the model for pairs and a narrative rating, saved in `.retrodoc/benchmark/judge.yaml`, outside the cache so `generate --force` leaves it; `--saved-judge` scores that saved file again, no LLM call unless `--second-call`; `--out` saves the figures as JSON, with the scoring version); `benchmark-table <dir> [--previous <dir>]` tabulates saved runs (mean, range, change; no change of recall, precision or judge's rating across scoring versions; a run whose domains or features the judge left unjudged is out of their `(judged)` figures and counted under the series; a run whose judge's rating of the narratives is more than 25 points off its self-rated score is out of the judge's narratives row and named under the series; the judge's pairs not audited, per kind; no LLM call); `search "<query>"` prints the best matches of the lexical search and `mcp` serves the docs to an agent over stdio (neither calls the LLM; both need a `generate` run); `ui [--bind <addr>]` serves the web interface of `retrodoc-web` (`127.0.0.1:8730` by default, `commands::ui::DEFAULT_BIND`; prints the URL once it listens; with no run yet it still starts and its home page says to run `generate`; a non-loopback `--bind` is warned of, the server having no authentication; `--ask [--max-rounds N]` serves the ask page, failing before it listens with no generated docs or no key of the pass `ask`, its calls counted under `ask` and saved under the command `ui` when Ctrl-C stops it: `serve` shuts down gracefully, answering the questions in flight first, a second Ctrl-C stopping at once, so the recap of `Ending::finish` runs; the pass `ask` is set once at start, so its wall time is the time the server ran). A `generate` that succeeds (not `--dry-run`) then saves the snapshot of the run (`commands/history.rs`, with the commit of `HEAD` read before the run, after the cost of `usage::finish`; `retrodoc_docs::history`, a failure only warned of). `main` is `#[tokio::main]` since `generate` awaits the pipeline. Logs (`tracing`) go to stdout, in color only on a terminal: a redirected log is plain text; `mcp` logs to stderr because its stdout carries the protocol. `commands/passes.rs` names the passes `generate` tracks, shared by the `in_pass` and `set_pass` sites, `TRACKED_PASSES`, the estimate and the provider lookups (`PassProviders::get`, `Run::concurrency`). `commands/workspace.rs` is the common start of the commands: `repo_root`, `Workspace::open` (root + `retrodoc.toml`), `Workspace::open_to_write` (the start of the commands of a single pass that write into the cache: `check_format`, a cache of another format refused, an older one included, then the format recorded, CFV-11, CFV-12; `surface`, which writes nothing, only calls `check_format`, as `scan` and `benchmark` do, CFV-14), `Workspace::ingest` (the docs `generate` writes, `<docs_dir>/functional` and `<docs_dir>/_retrodoc`, are left out of `files`, so they never change the tree shape a pass hashed), `source_paths`.

