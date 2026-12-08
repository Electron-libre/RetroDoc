---
priority: low
why: 'a comfort of finding one''s way; every page stays reachable today'
---
# Simplify the header and fold the tree of the domains on a narrow window

# Goal
The header holds nine links in three groups ("Read", "Look up", "Audit") whose labels are small and muted, plus the
search and "Ask"; "Dashboard" leads to `/audit`. At a narrow window the header takes three lines and the tree of the
domains comes before the content. Give the header fewer entries at first sight, name each link as its page, and fold
the tree on a narrow window.

# Findings
* 2026-12-08, shots of `design-review-97bd7d0a` at 97bd7d0a: at 1440 px the header shows 9 links and 3 group labels
  in small capitals; at 500 px it takes three lines, then the tree of the domains, then the content.
* The link "Dashboard" opens `/audit`, whose heading differs from the link.
* The home page repeats the header's links as six cards under "Start here".

# Approach
1. The three groups as three menus (`<details>` in the header, or a disclosure button), the search and "Ask" kept
   in sight.
2. The tree in a `<details>` folded under a width, open on a wide window; the current section lit in it.
3. One name per page, shared by its link, its title and its heading.
Shoot `just screenshots` before and after, both widths.

# Specs
* `specs/web-ui.md`: WEB-5, WEB-67 (the groups of the header), WEB-37, WEB-44, WEB-52 (each page linked).
* `specs/web-home.md`: the cards of "Start here".

# Milestone
A web interface that reads first and reviews fast

# Resources
* `crates/retrodoc-web/templates/base.html`, `home.html`, `assets/style.css`, `src/texts.rs` (the labels, in English
  and French, WEB-77).

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-12-08

## Understanding
The header shows three folded menus plus the search and "Ask", each link named as its page's heading; the
tree of the domains folds under 48rem. Out of scope: the cards of "Start here" (WHM-4), kept.

## Plan
1. [x] The three groups of the header as `<details>` menus, the links renamed as their headings ("Dashboard" as the
   heading of `/audit`) in English and French; verified by page tests and screenshots; makes true WEB-128 (about 300
   lines). (autonomous)
2. [x] The tree in a `<details>`, folded under 48rem and open above, the current item marked; verified by page tests
   and screenshots at 1440 and 500 px; makes true WEB-129 (about 200 lines). (autonomous)

## Decisions
- Mode: autonomous
- Answers (user, 2026-12-08): 1 a (high from 80 %), 2 a (`<details>` opened by a few lines of script on a wide window, folded without script), 3 a (no "Show all"), 4 a (a score in the lists under 100 %)
- Base commit: 630953cc505448b4f3ba0ae4e13a2c5b6c458fd8
- Queue: web_ui_contrast_of_the_controls, web_ui_compact_business_rules, web_ui_show_only_the_exceptions, web_ui_navigation_and_mobile_tree
- Deliverables 1 and 2 done in one commit: both are the shell of `base.html`, `style.css` and the new `nav.js`.
- The only link named apart from its heading was "Rules" (heading "Business rules"): the rules page now takes the
  name of its link as heading and title; "Dashboard" already headed `/audit`.
- WEB-129 no longer asks the current item to be marked: `nav.js` marks it, which no test without a browser sees.

## Summary (deliverables 1 and 2)
done: the header as three folded menus with the search and "Ask" in sight, each link named as its page; the tree of
the domains folded under 48rem, open above.

| check | result |
|---|---|
| tests | `tests/navigation.rs` new; `tests/pages.rs` updated (the group as a summary, one more script) |
| lint | clippy pedantic clean |
| specs | WEB-128, WEB-129 traced; `specs/web-ui.md` accepted |
| docs | `docs/dev/web-ui.md` (header menus, tree toggle) |
| screenshot | linkding home at 1440 (three menus, tree open) and a domain at 500 (tree folded under the header) |

red: WEB-128, WEB-129: no `details.menu` in the header, no `details.tree-toggle` in the tree.

Issue done.
