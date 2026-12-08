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
