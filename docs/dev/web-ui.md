# The look of the web interface

How to check a change of the look of `retrodoc ui` (`crates/retrodoc-web`), and the states each form must show.
The behaviour of the pages is in the `specs/web-*.md` specs (`web-ui.md` for what every page shares, one spec per page or
part of the interface, `web-ask.md` for the ask page); this file is about what they look like.

## Screenshots before and after

`just screenshots <base-url> <label>` (`scripts/screenshots.rs`) shoots every page of a running `retrodoc ui` with
headless Chrome, at 1440 px and 500 px wide (the narrowest window headless Chrome draws), into
`<runs directory>/screenshots/<label>/<kind>-<width>.png` (the runs directory is `$RETRODOC_RUNS_DIR`, else
`~/retrodoc-runs`, outside git), after removing the shots an earlier run left under that label. It finds one domain,
feature, use case, domain map, actor, code page and collected doc from the links of the home page, the fixed pages and the
pages they lead to, and searches the first word of the first domain; it warns about a kind of page it found no link
to, and stops on a page that does not answer 200.

Shoot the same docs before and after the change, with the ask page served (`--ask`; no question is asked, so no LLM
call is made, a placeholder key is enough):

```sh
DEEPSEEK_API_KEY=unused cargo run -p retrodoc-cli -- ui --ask --path <docs repo> --bind 127.0.0.1:8730
just screenshots http://127.0.0.1:8730 before-<commit>
```

The stylesheet is embedded in the binary: rebuild before the "after" shots, and hard-reload a browser that keeps
an older one cached.

## Captures of the user docs

The stills and GIFs of `docs/review-walkthrough.md` (in `docs/images/review-walkthrough/`) are shot by
`scripts/doc-captures/` (Node, `puppeteer-core`, the system Chrome, `ffmpeg`), which drives a running
`retrodoc ui --ask` like a reader: a visible pointer, eased moves, slow typing, each sequence recorded as WebM then
turned into a GIF. They were shot on a copy of a linkding run (public), the reviewer's name set in the copy's
`git config user.name`. Shoot them again when the look or the flow of the review changes:

```sh
cd scripts/doc-captures && npm install
DEEPSEEK_API_KEY=... retrodoc ui --ask --path <copy of a linkding run> --bind 127.0.0.1:8741
rm -f <copy>/.retrodoc/reviews.json <copy>/.retrodoc/edits.json        # start from no review
OUT=<dir> node tour.mjs                                   # every sequence but settle, no LLM call
OUT=<dir> CLIPS=settle node tour.mjs                      # settle calls the LLM (a few cents)
OUT=<dir> node stills.mjs                                 # the cropped stills, once the reviews are saved
```

`tour.mjs` names the linkding sections it reviews (those of `doc-captures-linkding`, the copy of a linkding run kept in the runs directory):
another run, or another application, needs its paths. Its `scrollIntoView` scrolls the box that holds an element
(the review panel) before the window, so that a click reaches a button under the fold of the panel. Keep the
GIFs under 2 MB each (880 px wide, 10 fps, 64 colours, as `lib.mjs` encodes them).

## Design variables

`:root` of `crates/retrodoc-web/assets/style.css` holds the colours of the charter (dark surfaces, gold as the one
accent, kept rare, silver beside it only for the brand; `--gold-dark` never for text; `diagrams.js` copies the colours, keep them in sync), the
spacing steps `--space-1` to `--space-6`, the radius `--radius-sm`, `--radius`, `--radius-pill`, the type scale
`--text-xs` to `--text-2xl` and `--control-height`. A component uses them rather than a literal value. `--border`
frames panels and cards; `--border-control` edges the fields, selects and chips, at least 3:1 on `--bg`, `--surface`
and `--surface-2`, and no text is under 12 px (WEB-130): `tests/contrast.rs` computes both from the stylesheet.

## Components

| component | markup | look |
|---|---|---|
| button | `<button>` (or `.button` on a link) | primary: gold, the one action of a form |
| | `class="secondary"` | on the surface: filter, show |
| | `class="quiet"` | text only: revert, start over |
| section actions | `review_bar.html` under the heading of a section page; `{% call m::section_actions(href, label, in_list) %}` on the rows of the debt list | one "Review" (`#review`, the panel of the form of the section): primary under the heading, the status of the review beside it as a badge (`span.review-state`, "Not reviewed" muted with none, the error of an unreadable `reviews.json` as a `low` badge); secondary on a row of a list (`in_list`), so that the gold stays rare |
| review panel | `aside.review-panel#review` (`section_form.html`), included at the end of the content of a section page, and after the list of the debt page when its address names `review=` | hidden until the address targets `#review` (`:target`, no script); then fixed at the right, `--panel-width` wide, focused (`tabindex="-1"`), the content narrowed beside it from 72rem (`main:has(…)`), over the content below; `a.close` at its top leads back to the bar (`#review-bar`); a save comes back with `#review` so it stays open (SFM-19); on the debt page `p.subject` names the section and `a.close` leads to the list (DRV-5) |
| field | `<label class="field"><span class="field-label">…</span> <control></label>`, `.hint` below | label above the control; `.field.wide` grows in a line of fields |
| form layouts | `.filters` | fields on one line, the button at their foot |
| | `form.compare` | the runs as `table.runs` with a `from` and a `to` radio per row, the compared rows lit, the swap link below |
| filter | `{% call m::filter_fields(filters) %}` in `form.filters`, `{% call m::active_filters(n, reset) %}` atop the list | the kinds as `fieldset.chips` of `.chip` radios (on the debt page, only the kinds of the run, each with its count, and the one asked: DBT-10), the others as selects; the checked chip and a select off "All" lit gold; the button in `<noscript>` |
| | `form.section-form`, `form.ask` | fields in a column, `.actions` for the buttons |
| | `section.review`, in the review panel | a panel on the surface: the review above its form, the status as `fieldset.chips status` with `p.hint.status-hint` under it (what each status means once saved, SFM-18), the fields of the text folded in `details.text-fields`, unfolded on "wrong" or "validated" |
| | `form.settle` under the form of `section.review`, with `ui --ask` only | one secondary button, "Settle with the agent", set apart by a rule; the ask page then names the section in `p.settling` above its exchanges, an exchange shows its proposal in `section.proposal` (a framed panel, the status as a badge, the comment then its evidence folded in `details.evidence`, muted and smaller, the fields as a `dl`, the link "Fill the form" as a `.button`), and the form it fills says so in `p.proposed`, gold-light, above its buttons (`specs/section-settle.md`) |
| table | `<table>`, `<thead>` | muted header, row lit on hover (not the heatmap nor the code) |
| wide table | `<div class="wide">` around a table with more columns than a screen holds (heatmap, trends) | scrolls in its own frame (at most 80 % of the viewport high), never the page; its header and its row headers (`th[scope="row"]`) stay in sight |
| header menus | `details.menu` (`name="top-menu"`) in `header.top`, one per group of WEB-67 | folded at first sight, the group as the summary with a ▾, its links in a panel on the surface under it; one open at a time, closed by a click outside or Escape (`assets/nav.js`); the search and "Ask" outside them; each link named as the heading of its page (WEB-128) |
| tree toggle | `details.tree-toggle` in `nav.tree` | its summary hidden on a wide window, where `nav.js` opens it; folded under 48rem, the summary naming the tree; `nav.js` marks the link of the current page (`aria-current`, gold-light) and opens its domain (WEB-129) |
| brand | `a.brand` in the header | the logo (`assets/retrodoc.svg`, a copy of `docs/logo/retrodoc.svg`), "Retro" in silver and "Doc" in gold, then the name of the application after a rule |
| actor index | `nav.actor-index`, the actors page, a `ul` per kind | the kinds side by side when the window holds them, a name per line with its counts (`.counts`, muted) at its right, the entry an old anchor targets underlined gold |
| actor domain | `section.actor-domain` on the page of an actor | a panel on the surface per domain, its counts muted beside its name, its features in a grid of columns (`ul.actor-features`), each its link then a `<details>` whose summary is its counts, the use cases folded under it with the `starts` badge; the breadcrumb above leads back to the actors page |
| debt row | `li.debt-item` of `debt_list.html` | `div.row-head` on one line that wraps: the kind badge, the section, feature and domain muted, `details.priority` pushed right (the value and a gold `<meter>` in its summary, the parts folded), then one action (Review, or a secondary "Open" for an item with a page and no form); `div.why-line` under it, indented under the name, for the score, the reason and the folder (DBT-40) |
| badge | `.badge` (`low`, `stale`, `review …`, `edited`) | pill, the label carries the meaning; a confidence takes `conf-low` (gold, under `LOW_CONFIDENCE_THRESHOLD`), `conf-medium` (muted) or `conf-high` (silver, from `view::HIGH_CONFIDENCE`, 80 %), its level in its `title`, the legend in `p.legend` of the footer of every page (WIT-30); the lists of features and use cases leave out a score shown as 100 % (`Confidence::full`, WIT-29) |
| prose | `main :is(p, ul, ol, dl, .narrative)` | at most 75ch wide; tables and diagrams keep the width of the content (WEB-131) |
| rule rows | `{% call m::rules(groups) %}` on the pages of a feature and a use case, the same rows in `domain.html` | `h3.rule-kind` per kind that has rules, its count muted (`view::by_kind`, `view::RULE_KINDS`); a rule as `details.rule`, its summary the confidence badge then the statement, folded under it in muted smaller text the rationale, entities, use cases, evidence and docs (on a domain page, its feature) (WIT-28) |
| card | `.card`, `.start-links li` | surface, border lit on hover |
| empty state | `<p class="empty">` | a dashed frame, muted text; says why it is empty and what to run or open |
| main action | `<p class="main-action">` under the heading of the home page | one primary button: the debt while it has items, else the map |
| form error | `{% call m::form_error(error) %}` above the buttons; `#ask-error` on the ask form | framed, the gold edge at its left; hidden when empty |
| page error | `#page-error` at the top of `<main>`, filled by `assets/forms.js` | same frame, for an error answer that is not HTML |
| notice | `{% call m::notice(saved, text) %}` above the buttons | gold-light word that fades out in 4 s (stays with reduced motion) |
| composer | `form.ask textarea`, `.keys` beside the button, `assets/ask.js` | one line growing to 12 (`field-sizing: content`, a script fallback); Enter sends, Shift+Enter breaks the line |
| suggestions | `ul.suggestions`, `button.secondary.suggestion` above the ask form | secondary buttons that wrap, normal weight; only on an empty conversation |
| indicator | `<span class="indicator" role="status">` in the form, `hx-indicator="find .indicator"` on it (`next .indicator` on the search box, which sends itself) | hidden; a spinner and a muted word while the request runs |
| hits panel | `#search-panel.search-panel` in `form.search`, filled with `search_panel.html` | under the box, on the surface; a row per hit: title (two lines at most), muted kind, badge; the gold link to the full page at its foot; hidden while empty; the box a combobox, `assets/search.js` for `/`, the arrows (the active hit lit, a gold edge at its left), Enter and Escape |

Tests find some forms and buttons by their exact markup (`<form class="filters"`, `<button type="submit" disabled>`):
add a variant class after the existing attributes.

## States of the forms

Each form shows each state that applies to it; a cross marks the states it must show. Their behaviour is WEB-102, WEB-106,
`specs/section-form.md` and WAK-40; `assets/forms.js` swaps the error answers that name their swap (`HX-Reswap`), clears the errors of a form at each send and drops `?saved` from the address bar.

| form | page | rest | hover | focus | disabled | pending | saved | error |
|---|---|---|---|---|---|---|---|---|
| search (top bar) | every page | x | | x | | x | | |
| ask (question, send, start over) | ask | x | x | x | x (a question runs) | x | | x |
| section (status, comment, name, description, narrative and its preview, the confirmation of an outdated edit, save, revert) | domain, feature, use case | x | x | x | | x | x | x |
| debt filters (kind chips, domain) | debt | x | x | x | | x | | |
| rules filters (kind chips, domain, feature) | rules | x | x | x | | x | | |
| run comparison (from, to, swap) | history | x | x | x | | x | | |

- **rest**: the control at rest, its label above it, its hint below.
- **hover**: a button, a chip or a select changes its border or background under the pointer.
- **focus**: a 2 px gold outline on the control the keyboard reached (`:focus-visible`).
- **disabled**: dimmed, the pointer not allowed, no hover.
- **pending**: the request is running: the submit button disabled, an indicator shown.
- **saved**: a short notice that the change was written, faded out after a few seconds.
- **error**: the message beside the field, the input kept.
