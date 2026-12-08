//! The human reviews of the sections (`specs/section-review.md`) as the pages show them: read from
//! `.retrodoc/reviews.json` at each request, so a review saved while the server runs shows on the
//! next page without a restart.

use retrodoc_docs::reviews::{
    self, Outdated, Review, Reviews, ReviewsError, Section, SectionKind, Status,
};
use retrodoc_docs::GeneratedDocs;

use crate::texts::{OutdatedTexts, ReviewTexts, WebTexts};
use crate::view::{find_feature, StaleFile};

/// The reviews of the repository of `docs`, none when the docs carry no repository.
///
/// # Errors
///
/// The file cannot be read or is of a later format.
pub fn load(docs: &GeneratedDocs) -> Result<Reviews, ReviewsError> {
    docs.repo_root()
        .map_or_else(|| Ok(Reviews::default()), reviews::load)
}

/// A section as its page names it: by its domain, and its feature for a use case.
#[derive(Debug, Clone)]
pub enum Place {
    Domain(String),
    Feature {
        domain: String,
        slug: String,
    },
    UseCase {
        domain: String,
        feature: String,
        slug: String,
    },
}

impl Place {
    /// The section the reviews name (REV-1).
    #[must_use]
    pub fn section(&self) -> Section {
        match self {
            Self::Domain(slug) => Section::new(SectionKind::Domain, slug),
            Self::Feature { slug, .. } => Section::new(SectionKind::Feature, slug),
            Self::UseCase { feature, slug, .. } => Section::use_case(feature, slug),
        }
    }

    /// The URL of its page, where its form posts.
    #[must_use]
    pub fn href(&self) -> String {
        match self {
            Self::Domain(slug) => format!("/domains/{slug}"),
            Self::Feature { domain, slug } => format!("/domains/{domain}/{slug}"),
            Self::UseCase {
                domain,
                feature,
                slug,
            } => format!("/domains/{domain}/{feature}/{slug}"),
        }
    }

    /// The page of the section, asked to say that its form saved it, its panel open (SFM-8,
    /// SFM-9, SFM-19).
    #[must_use]
    pub fn saved_href(&self) -> String {
        format!("{}?saved=1#review", self.href())
    }

    /// Whether `docs` hold it at that place: a feature in its domain, a use case in its feature.
    #[must_use]
    pub fn in_docs(&self, docs: &GeneratedDocs) -> bool {
        self.name_in(docs).is_some()
    }

    /// Its name in `docs`, when they hold it at that place.
    #[must_use]
    pub fn name_in(&self, docs: &GeneratedDocs) -> Option<String> {
        match self {
            Self::Domain(slug) => docs
                .domains()
                .iter()
                .find(|d| &d.slug == slug)
                .map(|d| d.name.clone()),
            Self::Feature { domain, slug } => {
                find_feature(docs, domain, slug).map(|f| f.name.clone())
            }
            Self::UseCase {
                domain,
                feature,
                slug,
            } => find_feature(docs, domain, feature).and_then(|_| {
                docs.use_cases_of(feature)
                    .find(|u| &u.slug == slug)
                    .map(|u| u.name.clone())
            }),
        }
    }
}

/// The statuses, in the order the form offers them, each with its key: the value the form sends
/// and the class of its badge, as the reviews file writes it.
pub const STATUSES: [(Status, &str); 3] = [
    (Status::Validated, "validated"),
    (Status::Wrong, "wrong"),
    (Status::ToReview, "to_review"),
];

/// The key of `status` ([`STATUSES`]).
#[must_use]
pub fn key(status: Status) -> &'static str {
    STATUSES
        .iter()
        .find(|(s, _)| *s == status)
        .map_or("", |(_, key)| key)
}

/// The status a form sends, `Some(None)` for the empty key (no review); `None` for a key outside
/// [`STATUSES`].
#[must_use]
pub fn parse(value: &str) -> Option<Option<Status>> {
    if value.is_empty() {
        return Some(None);
    }
    STATUSES
        .iter()
        .find(|(_, key)| *key == value)
        .map(|(status, _)| Some(*status))
}

/// The status of a review as a badge, its class the key of the status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviewBadge {
    pub status: Status,
    pub class: &'static str,
    /// The review no longer vouches for the section as it is now (`reviews::outdated`).
    pub outdated: bool,
}

impl ReviewBadge {
    #[must_use]
    pub fn of(status: Status, outdated: bool) -> Self {
        Self {
            status,
            class: key(status),
            outdated,
        }
    }

    /// The badge of the review of the section at `place`, `None` when it has none.
    #[must_use]
    pub fn of_place(docs: &GeneratedDocs, reviews: &Reviews, place: &Place) -> Option<Self> {
        reviews
            .get(&place.section())
            .map(|review| Self::of(review.status, reviews::outdated(docs, review).is_some()))
    }
}

/// Why a review or an edit is outdated, as text.
#[derive(Debug)]
pub struct OutdatedView {
    /// Of an edit, not of a review: says "since the edit".
    pub edit: bool,
    pub rewritten: bool,
    pub changed: Vec<StaleFile>,
}

impl OutdatedView {
    /// Of a review.
    #[must_use]
    pub fn of(outdated: &Outdated) -> Self {
        Self {
            edit: false,
            rewritten: outdated.rewritten,
            changed: outdated
                .changed
                .iter()
                .map(|(path, state)| StaleFile::of(path, *state))
                .collect(),
        }
    }

    /// Its words in the language of `t`: of an edit or of a review.
    #[must_use]
    pub fn texts(&self, t: &'static WebTexts) -> &'static OutdatedTexts {
        if self.edit {
            &t.edit.outdated
        } else {
            &t.review.outdated
        }
    }

    /// Of an edit.
    #[must_use]
    pub fn of_edit(outdated: &Outdated) -> Self {
        Self {
            edit: true,
            ..Self::of(outdated)
        }
    }
}

/// A status the form offers, or no review.
pub struct StatusOption {
    pub key: &'static str,
    pub label: &'static str,
    pub selected: bool,
}

/// The review of a section on its page, with the form that changes it.
#[derive(Debug, Default)]
pub struct ReviewView {
    /// Where the form posts: the page of the section.
    pub action: String,
    /// `None` when the section has no review.
    pub badge: Option<ReviewBadge>,
    pub comment: String,
    pub author: Option<String>,
    pub date: String,
    /// Why the reviews cannot be read, shown in place of the review.
    pub error: Option<String>,
    /// Why the review sent was refused or not saved, shown in the form above its buttons.
    pub form_error: Option<String>,
    /// Whether the form says that the section was saved (SFM-8).
    pub saved: bool,
    /// The comment the form holds when it is not that of the review: one sent by a save refused.
    pub draft: Option<String>,
    /// Whether the run has no such section, so that no review shows above the form.
    pub absent: bool,
    /// The status the form selects: that of the review, or the one sent by a save that failed.
    pub selected: Option<Status>,
    /// Why the review no longer vouches for the section as it is now.
    pub outdated: Option<OutdatedView>,
    /// The button that settles the section with the agent, with `ui --ask` only (STL-1).
    pub settle: Option<crate::ask::SettleButton>,
    /// Whether the form is filled with a verdict the agent proposed, which it says (STL-8).
    pub proposed: bool,
    /// The debt page the form is shown on, with its filters, which a save comes back to (DRV-2).
    pub back: Option<String>,
    /// The name and the page of the section, set with `back` on the debt page, where the panel names what it
    /// reviews (DRV-5).
    pub subject: Option<(String, String)>,
}

impl ReviewView {
    /// The review of the section at `place` of `docs` among `loaded`.
    #[must_use]
    pub fn of(docs: &GeneratedDocs, loaded: &Result<Reviews, ReviewsError>, place: &Place) -> Self {
        match loaded {
            Err(err) => Self {
                action: place.href(),
                error: Some(err.to_string()),
                ..Self::default()
            },
            Ok(reviews) => Self::shown(docs, place, reviews.get(&place.section())),
        }
    }

    /// `review` of the section at `place` of `docs`, none when it has no review.
    #[must_use]
    pub fn shown(docs: &GeneratedDocs, place: &Place, review: Option<&Review>) -> Self {
        let Some(review) = review else {
            return Self {
                action: place.href(),
                ..Self::default()
            };
        };
        let outdated = reviews::outdated(docs, review);
        Self {
            action: place.href(),
            badge: Some(ReviewBadge::of(review.status, outdated.is_some())),
            comment: review.comment.trim().to_string(),
            author: review
                .author
                .as_deref()
                .map(str::trim)
                .filter(|author| !author.is_empty())
                .map(str::to_string),
            date: review.reviewed_at.clone(),
            error: None,
            form_error: None,
            saved: false,
            draft: None,
            absent: false,
            selected: Some(review.status),
            outdated: outdated.as_ref().map(OutdatedView::of),
            settle: None,
            proposed: false,
            back: None,
            subject: None,
        }
    }

    /// The review as it is saved, `error` in its form, the form holding again what was sent,
    /// `status` and `comment`, so that saving again sends the same.
    #[must_use]
    pub fn refused(self, error: String, status: Option<Status>, comment: String) -> Self {
        Self {
            form_error: Some(error),
            selected: status,
            draft: Some(comment),
            ..self
        }
    }

    /// The form of a section the run does not have at `place`, `error` in it and what was sent.
    #[must_use]
    pub fn absent(place: &Place, error: String, status: Option<Status>, comment: String) -> Self {
        Self {
            action: place.href(),
            absent: true,
            ..Self::default()
        }
        .refused(error, status, comment)
    }

    /// Whether the form unfolds the fields of the text (SFM-2): the status `wrong` selected, or a
    /// save refused.
    #[must_use]
    pub fn unfolds(&self) -> bool {
        self.selected == Some(Status::Wrong) || self.form_error.is_some()
    }

    /// The choices of the form, labelled from `texts`: no review, then [`STATUSES`].
    #[must_use]
    pub fn options(&self, texts: &ReviewTexts) -> Vec<StatusOption> {
        std::iter::once(("", None))
            .chain(STATUSES.iter().map(|(status, key)| (*key, Some(*status))))
            .map(|(key, status)| StatusOption {
                key,
                label: status.map_or(texts.no_status, |status| texts.status(status)),
                selected: status == self.selected,
            })
            .collect()
    }
}
