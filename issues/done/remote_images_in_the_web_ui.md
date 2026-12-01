---
priority: medium
why: 'the beta README tells a tester what leaves the machine; a remote image fetched by the web interface is a leak the tester does not choose'
---
# Keep the web interface from fetching the remote images of the project's docs

# Goal
`retrodoc ui` shows the project's own Markdown docs; a Markdown image with an `http` or `https` URL (a CI or
coverage badge) is kept as an `<img>` to that URL, so the browser fetches it when the page is shown, which tells a
third party the name of the repository and the address of the reader. Expected: the web interface makes no request
outside the machine, a remote image shown as a link (or its alt text) the reader opens on purpose.

# Findings
* 2026-11-30: the `high` review of `issues/done/beta_readme_and_feedback_channel.md`: `led` and `safe_url` of
  `crates/retrodoc-web/src/collected.rs` keep `http`, `https` and `mailto` URLs, images included, and the pages set no
  Content-Security-Policy. The README now states the exception ("What leaves your machine").

# Approach
1. Render a remote image of the collected docs as a link with its alt text, in `collected.rs`.
2. And/or set a Content-Security-Policy on every page (`img-src 'self' data:`), which also guards the generated docs.
3. Then drop the exception from the README.

# Specs
* `specs/web-ui.md`: a requirement on what the pages may load.

# Milestone
A public beta

# Resources
* `crates/retrodoc-web/src/collected.rs`, `docs/crates/render-mcp-cli.md`, `README.md` ("What leaves your machine").

# Tracking

Done: all three deliverables committed; the `high` review findings fixed in deliverable 3.

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-01

## Understanding
The web interface must make no request outside the machine: a remote image (`http`, `https`, `//host`) of any Markdown
it renders (collected docs, narratives, ask answers and proposals) becomes a link with its alt text (WEB-126), and every
response carries a Content-Security-Policy that keeps the browser on the server (WEB-127). Both, as defence in depth.
Out of scope: the links a reader clicks; the split of `specs/web-ui.md` (`issues/done/split_the_web_ui_spec.md`).

## Plan
1. [x] Remote images as links: `render` of `collected.rs` turns a remote image into a link (its alt text inside a
   link), the README drops the exception; verified by tests of `tests/doc_pages.rs` and of the ask page; makes true WEB-126. (autonomous)
2. [x] Content-Security-Policy: a layer of the router sets the header on every response, the README says so; verified
   by a test of `tests/content_policy.rs` (a page, an asset, a 404, a refused request) and a headless Chrome check
   that the diagrams and `htmx` still work with no CSP violation in the console; makes true WEB-127, spec `accepted`. (autonomous)
3. [x] Fixes of the `high` review: the `hx-on` handlers of the ask page moved to `assets/ask.js` (the policy blocks
   `new Function`), no link nested in a remote image, a blank alt text shown as the URL, a `\` of a remote URL led
   as `/`, exact statuses in `tests/content_policy.rs`; verified by `doc_pages`, `content_policy` and a CDP drive of
   the ask page in headless Chrome. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: d017cc5acea02d728299b74e0e6cae5e796befa9
- Both measures, the links and the policy (answer 1 a).
- No split of `specs/web-ui.md` here: only WEB-126 and WEB-127 added (answer 2 a); the split is `issues/done/split_the_web_ui_spec.md`.

## Deliverable 2: Content-Security-Policy
done: the outermost layer of the router (`content_policy` of `lib.rs`) sets `CONTENT_POLICY` on every response, a
refused one included; the README and `docs/crates/render-mcp-cli.md` say so; `specs/web-ui.md` back to `accepted`.

| check | result |
|---|---|
| tests | pass (`tests/content_policy.rs`: a page, an asset, a 404, a foreign host, a cross-site post) |
| lint | pass |
| specs | WEB-126 and WEB-127 traced, spec `accepted` |
| docs | README, `docs/crates/render-mcp-cli.md` |
| browser | headless Chrome on a linkding run: maps drawn by `mermaid`, no console message on the map, domain map, use case, ask, debt and search pages; a probe page showed that a violation is logged |
| code review | `low`: no findings |

Code review: no findings

red: WEB-127: `assertion left == right failed: a page, left: None`

not verified: the stream of an ask question in a browser (it needs an LLM; `connect-src` falls back to `'self'`, the
same origin); the diagram of a use case page, folded in a closed `<details>`, drawn only on open (same `mermaid` as the maps)
decisions needed: none

## Deliverable 3: fixes of the `high` review
done: the 5 findings of the `high` review of `d017cc5a..2e5c29d3` fixed: the three `hx-on` handlers of the ask page
(`ask.html`, `running.html`) are listeners of `assets/ask.js` (the policy blocked their `new Function`), the running
exchange names its fallback in `data-fallback`; `OpenLinks` drops a link inside a remote image shown as a link, counts
only visible text as alt text, and leads a `\` of a remote URL as `/` (`remote_href`); `tests/content_policy.rs`
asserts each status and that no template holds `hx-on`.

| check | result |
|---|---|
| tests | pass (`doc_pages`, `content_policy`, `ask_page`) |
| lint | pass |
| specs | WEB-127 scenario on `hx-on` added, traced |
| docs | `docs/crates/render-mcp-cli.md` (the ask handlers) |
| browser | CDP drive of `/ask` in headless Chrome, a local LLM that refuses (no request out): form reset, button disabled while running then enabled, the error exchange replaced the running one, the `htmx:sseError` fallback replaced its exchange, no console message |
| code review | `low`: no findings |

Code review: no findings

red: WEB-126, WEB-127: `<a href="//cdn.example/b.png">slash</a> missing`; `no_template_holds_a_handler_the_policy_blocks` failed on `templates/ask.html`

not verified: a real stream failure (the fallback was fired by `htmx.trigger`); an answer of a real LLM
decisions needed: none
- A blank alt text made of a space keeps the space before the URL (`<a> https://…</a>`): shown the same.
