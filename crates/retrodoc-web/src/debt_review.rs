//! The review of the debt in place (`specs/debt-review.md`): the address of the debt page with
//! its filters, the form of a section it opens, and the item a save on it opens next.

use axum::http::HeaderMap;
use retrodoc_docs::GeneratedDocs;

use crate::ask::Probe;
use crate::collected::NarrativeLinks;
use crate::debt::{debt_page, DebtFilter};
use crate::edit_form::EditFormView;
use crate::review::{self, Place, ReviewView};
use crate::search::query_value;
use crate::texts::WebTexts;
use crate::view::Site;

/// The address of the debt page with the filters of `filter` (DRV-1).
#[must_use]
pub fn debt_address(filter: &DebtFilter) -> String {
    let pairs: Vec<String> = [("kind", &filter.kind), ("domain", &filter.domain)]
        .into_iter()
        .filter_map(|(name, value)| Some(format!("{name}={}", encoded(value.as_deref()?, b""))))
        .collect();
    if pairs.is_empty() {
        "/debt".to_string()
    } else {
        format!("/debt?{}", pairs.join("&"))
    }
}

/// `address` followed by `parameter`, after `?` or `&`.
fn with(address: &str, parameter: &str) -> String {
    let separator = if address.contains('?') { '&' } else { '?' };
    format!("{address}{separator}{parameter}")
}

/// The debt page with the filters of `filter` and the form of the section at `section_href`
/// open (SFM-7, DRV-1), without its `#review`, which the link adds.
#[must_use]
pub fn review_href(filter: &DebtFilter, section_href: &str) -> String {
    with(
        &debt_address(filter),
        &format!("review={}", encoded(section_href, b"/")),
    )
}

/// Whether `back` names the debt page, with or without a query (DRV-4).
#[must_use]
pub fn is_debt_address(back: &str) -> bool {
    back == "/debt" || back.starts_with("/debt?")
}

/// The filters the debt address `back` names.
#[must_use]
pub fn filter_of(back: &str) -> DebtFilter {
    let query = back.split_once('?').map(|(_, query)| query);
    let asked = |name| query_value(query, name).filter(|value: &String| !value.is_empty());
    DebtFilter {
        kind: asked("kind"),
        domain: asked("domain"),
    }
}

/// The place of the section whose page is `href`, when `docs` hold it (DRV-1).
#[must_use]
pub fn place_of(docs: &GeneratedDocs, href: &str) -> Option<Place> {
    let path = href.strip_prefix("/domains/")?;
    let parts: Vec<&str> = path.split('/').collect();
    if parts.iter().any(|part| part.is_empty()) {
        return None;
    }
    let place = match parts.as_slice() {
        [domain] => Place::Domain((*domain).to_string()),
        [domain, slug] => Place::Feature {
            domain: (*domain).to_string(),
            slug: (*slug).to_string(),
        },
        [domain, feature, slug] => Place::UseCase {
            domain: (*domain).to_string(),
            feature: (*feature).to_string(),
            slug: (*slug).to_string(),
        },
        _ => return None,
    };
    place.in_docs(docs).then_some(place)
}

/// The review and the form of the section whose page is `href`, as its page shows them, to open
/// on the debt page of `filter` (DRV-1): a save sends that page back. `None` for a page of no
/// section of the run.
pub(crate) fn panel(
    site: &Site,
    probe: &Probe,
    headers: &HeaderMap,
    docs: &GeneratedDocs,
    (filter, href): (&DebtFilter, &str),
) -> Option<(ReviewView, EditFormView)> {
    let place = place_of(docs, href)?;
    let subject = (place.name_in(docs)?, place.href());
    let loaded = review::load(docs);
    let review = ReviewView::of(docs, &loaded, &place);
    let review = ReviewView {
        back: Some(debt_address(filter)),
        subject: Some(subject),
        ..review
    };
    let links = NarrativeLinks::of(site, &place);
    let edit_form = EditFormView::of(docs, &place, &links);
    Some(probe.form(headers, None, &place, review, edit_form, &links))
}

/// The pages of the sections the items `filter` keeps offer the form of, in the order of the
/// list (SFM-7).
#[must_use]
pub fn sections_to_review(
    docs: &GeneratedDocs,
    filter: &DebtFilter,
    texts: &WebTexts,
) -> Vec<String> {
    debt_page(docs, filter, texts)
        .items
        .into_iter()
        .filter(|row| row.actions)
        .filter_map(|row| row.href)
        .collect()
}

/// The section a save of `saved` opens next (DRV-2): the first one after it in the list `before`
/// the save that the list `after` it still holds.
#[must_use]
pub fn next_after(before: &[String], after: &[String], saved: &str) -> Option<String> {
    let at = before.iter().position(|href| href == saved)?;
    before[at + 1..]
        .iter()
        .find(|href| after.contains(href) && href.as_str() != saved)
        .cloned()
}

/// The debt page of `filter` that a save comes back to, saying so, with the form of `next` open
/// when there is one (DRV-2).
#[must_use]
pub fn after_save(filter: &DebtFilter, next: Option<&str>) -> String {
    let saved = with(&debt_address(filter), "saved=1");
    match next {
        Some(next) => format!(
            "{}#review",
            with(&saved, &format!("review={}", encoded(next, b"/")))
        ),
        None => saved,
    }
}

/// `value` as a value of a query: its letters, digits, `-_.~` and the bytes of `kept` as they
/// are, every other byte percent-encoded.
fn encoded(value: &str, kept: &[u8]) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) || kept.contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: DRV-2 (internal: the order of the list before and after a save, which a page shows only in part)
    #[test]
    fn the_next_item_is_the_first_after_the_saved_one_still_listed() {
        let list = |items: &[&str]| items.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let before = list(&["/a", "/b", "/c", "/d"]);
        assert_eq!(
            next_after(&before, &list(&["/a", "/c", "/d"]), "/b"),
            Some("/c".into())
        );
        assert_eq!(
            next_after(&before, &list(&["/a", "/d"]), "/b"),
            Some("/d".into())
        );
        assert_eq!(next_after(&before, &list(&["/a", "/b"]), "/b"), None);
        assert_eq!(next_after(&before, &before, "/x"), None);
    }

    // spec: DRV-1 (internal: the encoding of a filter the query names)
    #[test]
    fn the_address_of_the_debt_page_encodes_its_filters() {
        let filter = DebtFilter {
            kind: Some("stale".into()),
            domain: Some("a&b c".into()),
        };
        assert_eq!(debt_address(&filter), "/debt?kind=stale&domain=a%26b%20c");
        assert_eq!(debt_address(&DebtFilter::default()), "/debt");
        assert_eq!(
            review_href(&DebtFilter::default(), "/domains/a&b/c#d"),
            "/debt?review=/domains/a%26b/c%23d"
        );
        assert_eq!(
            filter_of(&debt_address(&filter)).domain.as_deref(),
            Some("a&b c")
        );
    }
}
