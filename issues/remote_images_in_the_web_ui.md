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
