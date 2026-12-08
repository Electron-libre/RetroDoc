//! The header as three folded menus, each link named as its page, and the tree of the domains
//! folded on a narrow window (WEB-128, WEB-129).

mod support;

use support::{generated_repo, get};

/// The markup between the first `start` and the next `end`.
fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text
        .find(start)
        .unwrap_or_else(|| panic!("no {start} in {text}"));
    let rest = &text[from..];
    &rest[..rest
        .find(end)
        .unwrap_or_else(|| panic!("no {end} after {start}"))]
}

// spec: WEB-128
#[tokio::test]
async fn the_header_folds_its_groups_into_menus_the_search_in_sight() {
    let dir = generated_repo();
    let page = get(dir.path(), "/").await;
    let header = between(&page, "<header", "</header>");
    assert_eq!(
        header
            .matches("<details class=\"menu\" name=\"top-menu\">")
            .count(),
        3,
        "{header}"
    );
    assert!(
        !header.contains("<details class=\"menu\" name=\"top-menu\" open"),
        "{header}"
    );
    let last_menu = header.rfind("</details>").unwrap();
    let search = header.find("<form class=\"search\"").unwrap();
    assert!(last_menu < search, "the search outside the menus: {header}");
}

// spec: WEB-128
#[tokio::test]
async fn each_link_of_the_header_is_named_as_the_heading_of_its_page() {
    let dir = generated_repo();
    let page = get(dir.path(), "/").await;
    let header = between(&page, "<header", "</header>");
    let mut links = 0;
    for menu in header.split("<nav class=\"links\"").skip(1) {
        let menu = &menu[..menu.find("</nav>").unwrap()];
        for link in menu.split("<a href=\"").skip(1) {
            let href = &link[..link.find('"').unwrap()];
            let name = &link[link.find('>').unwrap() + 1..link.find("</a>").unwrap()];
            let target = get(dir.path(), href).await;
            assert!(
                target.contains(&format!("<h1>{name}</h1>")),
                "{href} is not headed {name}"
            );
            links += 1;
        }
    }
    assert!(links >= 8, "{header}");
}

// spec: WEB-129
#[tokio::test]
async fn the_tree_is_folded_until_a_wide_window_opens_it() {
    let dir = generated_repo();
    let page = get(dir.path(), "/").await;
    let tree = between(&page, "<nav class=\"tree\"", "</nav>");
    assert!(
        tree.contains("<details class=\"tree-toggle\">\n      <summary>"),
        "{tree}"
    );
    assert!(page.contains("<script src=\"/assets/nav.js\" defer></script>"));
    let script = include_str!("../assets/nav.js");
    assert!(script.contains("window.matchMedia(\"(min-width: 48rem)\")"));
    let style = include_str!("../assets/style.css");
    assert!(style.contains(".tree-toggle > summary { display: none; }"));
    assert!(
        style.contains(".tree-toggle:not([open]) > summary { display: list-item;"),
        "a tree left folded keeps its toggle"
    );
    let narrow = between(style, "@media (max-width: 48rem)", "\n}");
    assert!(
        narrow.contains(".tree-toggle > summary { display: list-item;"),
        "{narrow}"
    );
}
