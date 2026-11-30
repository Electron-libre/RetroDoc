---
priority: medium
why: 'on one of three applications a core business object (the categories of a feed reader) was left out of the docs, and an eighth of the use cases were paid for and thrown away'
---
# Keep the business resources out of the uncategorized bucket

# Goal
On Miniflux the clustering of the surface into domains got a cut answer, retried, and its retry left 11 resources
out, `category` among them. They went to `uncategorized`, whose features repeat those of the named domains and are
left out of the Markdown, after their use cases, rules and confidence were paid for. Expected: a resource that
names a business object lands in a named domain, and the features of the bucket are not generated twice.

# Findings
* 2026-11-30, Miniflux (`a5ff7e74`), deepseek-chat (`docs/findings.md` §17): the surface held 29 entities but 104
  resources, many synonyms (`entry`, `entries`, `unread entry`, `feed entry`); the domains answer was cut
  (`EOF while parsing a list at line 1 column 3426`); after the retry, `the domains left resources or entities out,
  bucketed into "uncategorized" resources=11`: `category`, `feed entry`, `feed counters`, `feed entries`,
  `feed errors`, `feed next check time`, `google reader integration`, `optional request field`,
  `subscription import`, `ui handler`, `user feeds`.
* Its 10 features (category management, bulk mark as read, feed refresh, feed unread counters, entry reading, Fever
  API, Google Reader API, OPML import, feed export, feed maintenance) repeat features of the named domains; their 26
  use cases are 13% of the run's 201.
* linkwarden, same day: 1 resource in the bucket (a mobile settings screen), 1 feature, 3 use cases.

# Approach
1. Measure on the frozen surface of the Miniflux run (no new `generate`): the domains pass alone, a few replays, to
   tell the cut answer from the clustering itself; check the `max_tokens` of the call against the size of the
   answer.
2. Candidates (combinable): fold the synonyms of a resource before the call (lemma, the entity it names); a second
   short call that places the left-out resources among the domains found; skip the features pass for a resource of
   the bucket whose entry points a named domain already holds.

# Milestone
A public beta

# Resources
* `crates/retrodoc-pipeline/src/domains/from_surface.rs` and its `//!` doc, `docs/crates/pipeline.md`,
  `specs/featureless-domains.md`, `docs/findings.md` §17.
* The saved run `beta_on_other_stacks-e1381bc-miniflux` of the runs directory (its `.log` and `.retrodoc/cache/`).

# Hints
* The domains pass is cheap (2 calls, 7.6k tokens in on Miniflux): replays cost cents; the features and use cases
  after it are what the bucket costs.
