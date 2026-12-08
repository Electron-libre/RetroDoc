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
