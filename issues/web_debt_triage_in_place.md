---
priority: high
depends_on: [web_ui_review_panel_beside_the_content, web_debt_rows_one_layout]
why: 'reviewing the debt is the main task of the interface and takes a round trip per item today'
---
# Review the debt items in place, one after the other

# Goal
Reviewing the debt takes, per item: open its page from the debt list, scroll to the form, save, go back to the
list, find the next item. On a run with 93 items, that is 93 round trips, with no sign of how many are done. Let the
reader review an item from the debt page itself (the review panel opened beside the list), go to the next item once
saved, and see how far they are.

# Findings
* 2026-12-08, linkding run at 97bd7d0a: the debt page lists 93 items; each "Review" (SFM-7) leaves the page for the
  page of the section.
* The page shows no count of the items reviewed or left.

# Approach
1. The review panel of `web_ui_review_panel_beside_the_content` opened on the debt page for the item chosen,
   filled by htmx from the section, the list kept beside it.
2. Once saved, the next item of the filtered list opens; the saved item shows its new status badge in the list.
3. A progress line atop the list: items reviewed / items listed, with the active filters.
4. Keyboard keys (next, previous, a status each), named in a hint, off while a field has the focus.

# Specs
* `specs/debt-view.md`: DBT-1, DBT-12, new requirements for the progress and the in-place review.
* `specs/section-form.md`: SFM-7, SFM-H3.

# Milestone
A web interface that reads first and reviews fast

# Resources
* `crates/retrodoc-web/src/debt.rs`, `templates/debt.html`, `templates/debt_list.html`, `src/section_form.rs`,
  `assets/forms.js`.

# Hints
* A save answers with a redirect to `?saved=1` today (SFM-8): the in-place save needs a fragment answer instead.
* The debt list is read again at each request (DBT-34): a saved item may leave the filtered list.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-08

## Understanding
On the debt page, "Review" opens the form of the item's section in the panel of SFM-19 beside the list
(`/debt?<filters>&review=<path>#review`); a save from there reloads the debt page with the same filters and the form of
the next item; a line says how many items are settled. Out of scope: keyboard keys (a non-goal of `specs/debt-review.md`).

## Plan
1. [x] The form on the debt page: `review=<path>` renders the section form of that path in the panel, the rows'
   "Review" pointing there; verified by debt page tests; makes true DRV-1, SFM-7 (about 450 lines). (autonomous)
2. [x] Save and next: the form sends the debt address back, the save answers with the debt page and the next item,
   other addresses ignored; the settled line; verified by save tests through the router; makes true DRV-2, DRV-3,
   DRV-4 (about 450 lines). (autonomous)

## Decisions
- Mode: autonomous
- Answers (user, 2026-12-08): 1 a (`:target` panel), 2 a (`specs/debt-review.md`), 3 a (no keys), 4 a (close each issue once done)
- Base commit: 2d5d8059e09e53d0934a731100383188ceed70bd
- Queue: web_ui_review_panel_beside_the_content, web_debt_rows_one_layout, web_debt_triage_in_place
- Rests on: DRV-1 to DRV-4, SFM-7, SFM-9, SFM-19, DBT-40, FIX-*; `src/debt.rs`, `src/section_form.rs`, `src/pages.rs`,
  `src/lib.rs` (routes), `templates/debt.html`, `templates/debt_list.html`, `templates/section_form.html`,
  `assets/style.css`.
- File size: `src/texts.rs` and `tests/debt_page.rs` are over the limit: the labels go in `src/texts/debt.rs`, the
  tests in a new `tests/debt_review.rs`.
- Deliverables 1 and 2 done in one commit: the row link of 1 and the `back` of 2 share the same files and tests.
- DRV-5 added during the work: the panel on the debt page named no section and closed to `#review-bar`, which the
  debt page lacks (seen on a screenshot of the linkding run); it now names the section and closes to the list.

## Summary (deliverables 1 and 2)
done: "Review" on a debt row opens the section form beside the list; a save comes back to the next item; "n of m
settled" above the list; the panel names its section.

| check | result |
|---|---|
| tests | `cargo test -p retrodoc-web` green |
| lint | clippy pedantic clean |
| specs | `specs/debt-review.md` accepted, DRV-1 to DRV-5 traced |
| docs | `docs/crates/render-mcp-cli.md`, `docs/dev/web-ui.md` |
| screenshot | linkding run, 1440 wide: panel beside the list |

red: DRV-1, DRV-2, DRV-3, DRV-4: the rows linked `<section>#review` and the save answered `<section>?saved=1#review`.
not verified: the GIFs and stills of `docs/review-walkthrough.md` (a paid settle run).

## Review of the whole issue (high, `b2d1df92..HEAD`)
Code review: 3 findings.
- fixed: the "Saved." notice showed in the form of the next item, and nowhere after the last one; now above the list
  (DRV-2 amended, tested).
- fixed: the `review=` path is percent-encoded but for `/`.
- not fixed: "n of m settled" counts fixed sections with the items left, as DRV-3 states; the kinds no review
  settles (set apart, undocumented, stale) keep it under m. Not filed: no real case shows it misleads.

Issue done: both deliverables and the review fixes committed.
