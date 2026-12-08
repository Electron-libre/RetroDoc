---
id: DRV
status: accepted
adrs: [0039, 0044]
---

# Review of the debt in place

## Intent

The debt page of `retrodoc ui` opens the form of a section beside its list and, once saved, the form of the next
item, so that whoever audits the docs reviews the debt one item after the other without leaving the page, and sees
how much of it is settled.

## Requirements

### Behaviour

- **DRV-1** (deterministic) The debt page asked with `review=<path>` naming the page of a domain, a feature or a use
  case of the run must show, beside its list, the form of that section as its page holds it (`specs/section-form.md` SFM-19), its panel open,
  and the filters of the query kept by its links; a `review` naming no such page shows no form.
- **DRV-2** (deterministic) A save of the form shown on the debt page must answer, once saved, as `specs/section-form.md` SFM-9 does but
  naming the debt page with the same filters, `saved=1` and `review=` the first item after the saved section in the
  list as the filters keep it once saved that offers a form, the list read again, or no `review` when none is left;
  the debt page then says above its list that the save was done, not in the form of the next item.
- **DRV-3** (deterministic) The debt page must say, above its list, how many of the items the filters keep are
  settled: the rows of its list of fixed sections (`specs/debt-fixed.md`) the filters keep, out of those plus the
  items listed.
- **DRV-5** (deterministic) The form shown on the debt page must name the section it reviews, linking its page, and
  its link that closes it must lead back to the debt page with the same filters and no `review`.

### Contract

- **DRV-4** (deterministic) A save must answer as DRV-2 only when the page it names is `/debt`, with or without a
  query; any other return address sent with it is ignored, the save then answering as SFM-9.

## Scenarios

- **DRV-H1** (happy; DRV-1, DRV-2, DRV-3) Given a list of three items of low confidence, when the auditor follows
  "Review" (`specs/section-form.md` SFM-7) on the first, its form opens beside the list; they validate it and save,
  then the page says one of three is settled, lists the section among the fixed ones and opens the form of the second
  item.
- (DRV-1) Given `review=/domains/unknown`, then the debt page shows its list and no form.
- (DRV-2) Given the last item of the list, when its form is saved validated, then the page names no `review` and
  shows no form.
- (DRV-5) Given the form of `Ship an order` open on `/debt?kind=stale`, then the panel names `Ship an order`, links
  its page, and closes to `/debt?kind=stale`.
- (DRV-3) Given filters that keep no item and no fixed section, then the page says nothing of what is settled.
- (DRV-4) Given a save that sends `https://elsewhere.example/` as its return address, then it answers with the page of
  the section, as SFM-9.

## Non-goals

- No keys of the keyboard to move through the items or to pick a status: the form keeps the keys of the browser.
- No save without a reload of the page: a save loads the debt page again, its list read again.
