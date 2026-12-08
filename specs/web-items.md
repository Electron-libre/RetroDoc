---
id: WIT
status: accepted
adrs: [0039]
---

# Item pages of the web interface

## Intent

The pages of a domain, a feature and a use case of `retrodoc ui` show whoever takes an application over what
the last run says of each item, with its scores, its evidence and the human review and edit it holds, one item per
page, each a link away from the items above and beside it.

## Requirements

### Behaviour

- **WIT-1** (deterministic) The page of a domain, `/domains/<domain>`, must show in this order its name, its
  description, its confidence, its features each with its confidence and description (the back-office ones under
  "Administration and technical"), the business rules of its features each with its feature, and the existing docs
  that document or contradict it.
- **WIT-2** (deterministic) The page of a feature, `/domains/<domain>/<feature>`, must show in this order its name, its
  description, its confidence, its use cases each with its confidence and description (those `UseCase::is_technical`
  sets apart under "Administration and technical"), its business rules each with its kind, confidence, entities, the
  use cases it applies to and its evidence, the existing docs that document or contradict it, its source files and
  its entry points.
- **WIT-3** (deterministic) The page of a use case, `/domains/<domain>/<feature>/<use case>`, must show in this order
  its name, its description, its confidence, its business-language score, its primary actor, the entry points that
  trigger it, its narrative, the business rules that apply to it, its steps each with its actor and whether it is
  human or a system, its action, its detail and its cited lines (`path:start-end`), its diagram and the existing docs
  that document or contradict it.
- **WIT-4** (deterministic) The pages of a domain, a feature and a use case must show a breadcrumb linking to the
  home page and to each level above the page.
- **WIT-5** (deterministic) The page of a use case must link to the previous and the next use case of its feature, in
  the order of the run, each labelled with its name; the first has no previous link and the last no next one.
- **WIT-6** (deterministic) The page of a domain, a feature or a use case must show the review of its section
  (REV-1): its status as a badge under its heading (SFM-6), and its status, comment, author and date atop its form
  (SFM-19); with no review, that it is not reviewed.
- **WIT-7** (deterministic) The page of an edited domain, feature or use case (`specs/section-edit.md`) must say,
  before its review, that the section holds a human edit: the fields it changes, its author when it has one and its
  date; a section with no edit shows none.
- **WIT-8** (deterministic) The page of a use case must show its narrative, and the narrative the last run
  generated for its edit (WIT-22), rendered from Markdown by the rules of a collected doc: its raw HTML shown as
  text (WCD-16), a link or an image whose URL has an unsafe scheme shown as its text alone (WCD-17).
- **WIT-28** (deterministic) The business rules a page of a domain, a feature or a use case shows (WIT-1 to WIT-3)
  must be grouped under one sub-heading per kind that has rules, in the order validation, permission, state
  transition, limit, computation, each with its count; each rule shown as one row of its confidence and its statement, its
  feature or use case, entities and evidence folded under it.
- **WIT-29** (deterministic) In the lists of features of a domain page and of use cases of a feature page, a
  confidence must be shown, with its rationale, only when it is under 100 %; the page of the item keeps it in full.
- **WIT-30** (deterministic) A confidence badge must show one of three levels, low (under
  `LOW_CONFIDENCE_THRESHOLD`), medium (under 80 %) and high, each with
  its own colour, every page that shows one holding a legend naming the three levels and their bounds.

### Contract

- **WIT-9** (deterministic) A confidence below `LOW_CONFIDENCE_THRESHOLD` must be shown flagged as low.
- **WIT-10** (deterministic) A domain one of whose features cites a file modified or deleted since the run must be
  shown flagged as stale.
- **WIT-11** (deterministic) Every score shown on a page of a domain, a feature or a use case must be shown with its
  rationale when it has one.
- **WIT-12** (deterministic) The page of a feature or a use case must be flagged as stale, with the files that
  changed, when a file its source files or its cited lines name was modified or deleted since the run.
- **WIT-13** (deterministic) A back-office feature must be flagged as such on its page.
- **WIT-14** (deterministic) The narrative of a use case must be flagged as unbacked, with the rationale, when the
  confidence pass judged it unsupported by the cited code (`narrative_check` at 0).
- **WIT-15** (deterministic) Each existing doc section that documents or contradicts an item must be shown as a link
  to `/docs/<path>#<anchor of its heading>` labelled with its path and heading, and a contradiction with what the doc
  states otherwise.
- **WIT-16** (deterministic) The status 404 and the not-found page must answer a domain, a feature or a use case
  slug the last run does not have, or a feature asked under a domain it does not belong to; a domain slug of a map
  (`/map/<domain>`) too.
- **WIT-17** (deterministic) Each row of a list of sections must show the status of its review as a badge beside its
  confidence, and no badge when it has no review: the domains of the home page, the features of the page of a domain,
  the use cases of the page of a feature.
- **WIT-18** (deterministic) The reviews must be read from `.retrodoc/reviews.json` at each request, so that a page
  shows a review sent before it without a restart of `retrodoc ui`.
- **WIT-19** (deterministic) The page of a section must show, in place of its review, the error of a
  `.retrodoc/reviews.json` that cannot be read or is of a later format (REV-10).
- **WIT-20** (deterministic) The review of a section on its page must be flagged outdated when it is (REV-20,
  REV-21), with its reasons: the section rewritten since the review, the files changed since the review.
- **WIT-21** (deterministic) The badge of a review in a list of sections (WIT-17) must say when the review is
  outdated.
- **WIT-22** (deterministic) The edit of a section on its page must be flagged outdated when it is (SED-34, SED-35),
  with its reasons as WIT-20 says, and show, beside each field the edit changes, the text the last run generated for
  it: folded under the edit when the edit is not outdated, unfolded when it is.
- **WIT-23** (deterministic) Each row of a list of sections (WIT-17) must show a mark when its section holds a human
  edit, and none when it holds none.
- **WIT-24** (deterministic) The form of a use case (`specs/section-form.md` SFM-1) must hold a preview of its narrative, filled with the
  narrative the form holds rendered as WIT-8, that the form asks again with `htmx` by a `POST` to `/preview`
  followed by the URL of the page of the use case (`/preview/domains/<d>/<f>/<u>`) of its field `narrative` when that field changes (`hx-trigger="input changed delay:500ms"`), the answer swapped into
  the preview; the form of a domain or of a feature holds none.
- **WIT-25** (deterministic) A `POST` to `/preview/domains/<d>/<f>/<u>` must be answered with the status 200 and
  the `narrative` it sends rendered as the narrative of that use case (WIT-8), without the layout of a page, empty
  when the narrative is empty or absent, with no file written (WEB-12); the status 404 when the last run has no such
  use case.
- **WIT-26** (deterministic) A heading of a narrative rendered as WIT-8 must carry no `id` and be shown two
  levels below its Markdown level, under the `h2` of its section: `#` as an `h3`, `##` as an `h4`, any deeper level
  as an `h6`.
- **WIT-27** (deterministic) A relative link or image of a narrative rendered as WIT-8 must be resolved against
  the path of the Markdown page of its use case (`<docs dir>/functional/<domain>/use-cases/<feature>/<use case>.md`
  from the repository root): to `/docs/<path>`, its fragment kept, when a collected doc is at the resolved path;
  else shown as its text alone. A link of a fragment alone is kept as written.

## Scenarios

- **WIT-H1** (happy; WIT-1, WIT-2, WIT-3, WIT-4, WIT-8) Given a run whose domain `Billing` holds the feature
  `pay-invoice` and its use case `pay-by-card`, when the reader opens `/domains/billing` and follows the feature then
  the use case, then each page shows what the run says of its item, and the page of the use case its narrative
  rendered and its steps, under a breadcrumb back to the feature and the domain.
- **WIT-H2** (happy; WIT-3, WIT-6, WIT-7) Given a use case whose narrative a reviewer edited and which they marked
  `wrong` with a comment, when the reader opens its page, then it says the section holds a human edit of its
  narrative, by its author, then shows the review with its status, its comment and its author.
- (WIT-10) Given a cited file with no recorded hash (left out by the file budget), then the domain is not flagged.
- (WIT-2) Given a feature with no use case, then the page says none could be derived from the code.
- (WIT-3) Given a use case with no narrative (artifacts from before it existed), then the page shows the steps
  without a narrative section.
- (WIT-3) Given a step with no cited line, then it is shown without cited lines; a reference with only a start line
  shows `path:start`, one with no line shows the path.
- (WIT-11) Given a use case with no business-language score, then the page shows no business-language line.
- (WIT-12) Given a cited file with no recorded hash, then the page is not flagged.
- (WIT-14) Given a narrative judged partly backed (`narrative_check` above 0), then it is not flagged.
- (WIT-15) Given a doc section with no heading, then the link points to the file with no anchor.
- (WIT-15) Given a doc path with a `#`, a `?` or a space, then they are percent-encoded in the link.
- (WIT-15, WCD-15) Given a link of WIT-15, then it opens the page of the collected doc at the heading of its section.
- (WIT-16) Given a feature slug under the slug of another domain, then it answers 404 rather than the feature.
- (WIT-5) Given a feature with a single use case, then its page has neither a previous nor a next link.
- (WIT-6) Given a review with no author (no `user.name`), then the page shows its status, comment and date only.
- (WIT-17) Given a feature marked `wrong`, then its row on the page of its domain carries the badge, and its use
  cases' rows on its own page carry none.
- (WIT-19) Given a `reviews.json` holding invalid JSON, then the pages of the sections are still served, naming it.
- (WIT-22) Given a use case whose narrative is edited, when a later run rewrites it, then its page shows the edited
  narrative, the edit outdated as "rewritten" and the new generated narrative.
- (WIT-20) Given an outdated review, when the form saves the same status again (SFM-3), then the review is no longer
  flagged outdated (REV-22).
- (WIT-8, WIT-25) Given a narrative holding `<script>alert(1)</script>`, then the page and the preview show it as
  text.
- (WIT-25) Given a narrative holding `[x](javascript:alert(1))`, then the preview shows `x` with no link.
- (WIT-26) Given a narrative shown on the page and in the preview of its edit, then no `id` of the page comes from
  it, so none is repeated.
- (WIT-27) Given `[guide](../../../../../guide.md#setup)` in a narrative whose page is under `docs/` and a collected
  `guide.md`, then the link leads to `/docs/guide.md#setup`.
- (WIT-27) Given a relative link that climbs above the repository root, or a root path (`/guide.md`), then it is
  shown as its text alone.
- (WIT-27) Given `%2E%2E/` in a relative link, then it climbs as `../` does; given an email autolink
  (`<ada@example.org>`), then it stays a `mailto:` link.
- (WIT-27) Given a run with no reconciliation of the collected docs, then the links still resolve from the docs dir
  of the config.

- (WIT-28) Given a feature with rules of two kinds, then its page shows two sub-headings with their counts, and a
  rule's evidence only once its row is unfolded.
- (WIT-29) Given a feature whose use cases score 100 % but one at 88 %, then its list shows the score and reason of
  that one only.
- (WIT-30) Given a score exactly at a bound, then it takes the higher level.

## Non-goals

- No resolution of a link of a narrative to another generated page (a feature, a use case): it is shown as its text
  alone. The answers of the ask page keep the rules of a collected doc.
- No preview of the name nor of the description: the pages show them as plain text. Without JavaScript the preview
  shows the narrative of the page and is not asked again, and the revert is sent with no confirmation.
- No reason of an outdated review in the badge of a list (WIT-21): the page of the section gives them.
