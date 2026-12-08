// The navigation (specs/web-ui.md): the menus of the header close when another opens (`name`), on
// a click outside them and on Escape (WEB-128); the tree of the domains opens on a window of 48rem
// or more and folds under it (WEB-129), the link of the current page marked and its domain open.
(function () {
  "use strict";

  const menus = () => document.querySelectorAll("header.top details.menu[open]");
  document.addEventListener("click", function (event) {
    menus().forEach(function (menu) {
      if (!menu.contains(event.target)) menu.open = false;
    });
  });
  document.addEventListener("keydown", function (event) {
    if (event.key !== "Escape") return;
    menus().forEach(function (menu) {
      menu.open = false;
      menu.querySelector("summary").focus();
    });
  });

  const tree = document.querySelector("details.tree-toggle");
  if (!tree) return;
  const wide = window.matchMedia("(min-width: 48rem)");
  const follow = function () { tree.open = wide.matches; };
  follow();
  wide.addEventListener("change", follow);

  let path = window.location.pathname;
  try { path = decodeURI(path); } catch (_) { /* a path that does not decode is matched as is */ }
  const here = Array.from(tree.querySelectorAll("a")).find(function (link) {
    return link.getAttribute("href") === path;
  });
  if (here) {
    here.setAttribute("aria-current", "page");
    const domain = here.closest("li > details");
    if (domain) domain.open = true;
  }
})();
