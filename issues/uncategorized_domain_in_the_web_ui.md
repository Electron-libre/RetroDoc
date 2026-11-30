---
priority: medium
why: 'a broken link on every page that cites a feature of the bucket is the first thing a tester clicking around meets; the Markdown and the web interface also disagree on what is documented'
---
# Show the uncategorized bucket the same way in the docs and the web interface

# Goal
The domain that gathers what no domain claimed (`uncategorized`) is left out of the Markdown docs, but the web
interface shows its features and use cases from the rules, actors, glossary, debt and code pages, and links them to
`/domains/uncategorized`, which answers 404. Expected: one rule for both readers, either the bucket left out of the
web interface too (no link to it, its items not listed), or a page for it in both, marked as unplaced.

# Findings
* 2026-11-30, linkwarden (`24adcc14`) and Miniflux (`a5ff7e74`), deepseek-chat (`docs/findings.md` §17): a crawl of
  every page of `retrodoc ui` gave one error on each, `404 /domains/uncategorized`, linked from the feature pages
  under it; on Miniflux about 30 pages (`/debt`, `/rules`, `/glossary`, `/actors/...`, `/code/...`) link into the
  bucket. spring-petclinic-rest, with no bucket, had no error on its 160 pages.
* `specs/featureless-domains.md`: "The "uncategorized" bucket: it is already left out of the docs."

# Approach
1. Reproduce on the saved Miniflux run (no LLM call): the crawl of the web interface.
2. Decide which reader is right (the Markdown leaves the bucket out on purpose); likely: leave its items out of the
   read model of the web interface as the render does, else give the bucket a page in both.
3. A test of the web interface that no page links to a 404.

# Specs
* `specs/web-ui.md` (a requirement on the bucket), and `specs/featureless-domains.md` if the rule of the docs moves.

# Milestone
A public beta

# Resources
* `crates/retrodoc-web`, `crates/retrodoc-docs` (the read model), `crates/retrodoc-render` (how the bucket is left
  out), `docs/findings.md` §17.
* The saved runs `beta_on_other_stacks-e1381bc-miniflux` and `-linkwarden` of the runs directory.
