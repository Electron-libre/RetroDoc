//! The feedback of a tester (`specs/feedback-export.md`): the human reviews of the docs turned into
//! anonymous figures a tester can attach to their report. The verdicts are counted per kind of
//! section and listed one row per review beside the scores of the section, with the size of the
//! application and the cost of its last `generate`, but no name, text or path of the application.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::Path;

use retrodoc_core::artifacts::source_hashes::SourceHashes;
use retrodoc_core::artifacts::usage::{load_history, RunUsage};
use retrodoc_core::model::ConfidenceScore;
use serde::Serialize;

use crate::audit::{reviewed, sections_of};
use crate::read_model::GeneratedDocs;
use crate::reviews::{self, find_in, Found, Review, Reviews, Section, SectionKind, Status};
use crate::store::kind_key;

/// The format of the file written now.
pub const VERSION: u32 = 1;

/// The feedback of a repository, as the file holds it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Feedback {
    pub version: u32,
    /// The version of the `retrodoc` binary that wrote it.
    pub retrodoc: &'static str,
    /// The domains, the features and the use cases, in this order.
    pub sections: Vec<KindCounts>,
    /// One row per review of a section the docs hold, by kind, status, then scores.
    pub reviews: Vec<ReviewRow>,
    /// `None` with no `source-hashes.json`.
    pub application: Option<Application>,
    /// The last `generate` of `usage.json`, `None` with none.
    pub run: Option<Run>,
}

/// The sections of one kind and what the humans did of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KindCounts {
    pub kind: &'static str,
    pub sections: usize,
    pub reviewed: usize,
    pub validated: usize,
    pub wrong: usize,
    pub to_review: usize,
    pub outdated: usize,
    pub edited: usize,
}

/// One review, with nothing that names its section.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReviewRow {
    pub kind: &'static str,
    pub status: Status,
    pub outdated: bool,
    pub edited: bool,
    /// Rounded to two decimals, `None` when the section was not scored.
    pub confidence: Option<f64>,
    /// A use case only.
    pub business_language: Option<f64>,
    /// Given only when the tester asked for the comments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

/// The size of the application, as the last complete `generate` hashed its source files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Application {
    pub source_files: usize,
    /// The source files per extension, lowercase, `""` for a file with none.
    pub extensions: BTreeMap<String, usize>,
}

/// What the last `generate` cost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Run {
    pub wall_ms: u64,
    /// By model name.
    pub models: Vec<ModelUse>,
}

/// The calls and tokens of one model, summed over the passes of the run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ModelUse {
    pub model: String,
    pub calls: u64,
    /// Among `calls`, those the provider answered with no usage: their tokens are unknown.
    pub calls_without_usage: u64,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub cached_tokens: u64,
}

const KINDS: [SectionKind; 3] = [
    SectionKind::Domain,
    SectionKind::Feature,
    SectionKind::UseCase,
];

/// The feedback of `docs` and their `reviews`, the comments of the reviews given only when
/// `with_comments`; the size and the run are read from the repository of `docs`, none without one.
#[must_use]
pub fn feedback(docs: &GeneratedDocs, reviews: &Reviews, with_comments: bool) -> Feedback {
    let edited = |section: &Section| {
        docs.edits()
            .get(section)
            .is_some_and(|edit| !edit.changed().is_empty())
    };
    let sections = KINDS
        .iter()
        .zip(reviewed(docs, reviews))
        .map(|(kind, counts)| KindCounts {
            kind: kind_key(*kind),
            sections: counts.share.total,
            reviewed: counts.share.count,
            validated: counts.validated,
            wrong: counts.wrong,
            to_review: counts.to_review,
            outdated: counts.outdated,
            edited: sections_of(docs, *kind)
                .iter()
                .filter(|s| edited(s))
                .count(),
        })
        .collect();
    let held: Vec<_> = KINDS.iter().map(|kind| sections_of(docs, *kind)).collect();
    let mut rows: Vec<ReviewRow> = reviews
        .reviews()
        .iter()
        .filter(|r| held.iter().any(|sections| sections.contains(&r.section)))
        .filter_map(|r| row(docs, r, edited(&r.section), with_comments))
        .collect();
    rows.sort_by(row_order);
    let root = docs.repo_root();
    Feedback {
        version: VERSION,
        retrodoc: env!("CARGO_PKG_VERSION"),
        sections,
        reviews: rows,
        application: root.and_then(application),
        run: root.and_then(|root| {
            load_history(root)
                .into_iter()
                .rev()
                .find(|run| run.command == "generate")
                .map(|run| cost(&run))
        }),
    }
}

fn row(
    docs: &GeneratedDocs,
    review: &Review,
    edited: bool,
    with_comments: bool,
) -> Option<ReviewRow> {
    let (confidence, business_language) = match find_in(docs.sections(), &review.section)? {
        Found::Domain(domain) => (domain.confidence.as_ref(), None),
        Found::Feature(feature) => (feature.confidence.as_ref(), None),
        Found::UseCase(use_case) => (
            use_case.confidence.as_ref(),
            use_case.business_language.as_ref(),
        ),
    };
    Some(ReviewRow {
        kind: kind_key(review.section.kind),
        status: review.status,
        outdated: reviews::outdated(docs, review).is_some(),
        edited,
        confidence: confidence.map(rounded),
        business_language: business_language.map(rounded),
        comment: with_comments.then(|| review.comment.clone()),
    })
}

fn rounded(score: &ConfidenceScore) -> f64 {
    (f64::from(score.value) * 100.0).round() / 100.0
}

/// By kind, status, confidence, business language, then the rest, never by the section.
fn row_order(a: &ReviewRow, b: &ReviewRow) -> Ordering {
    let kind = |row: &ReviewRow| KINDS.iter().position(|k| kind_key(*k) == row.kind);
    let status = |row: &ReviewRow| match row.status {
        Status::Validated => 0,
        Status::Wrong => 1,
        Status::ToReview => 2,
    };
    let score = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        (a, b) => a.is_some().cmp(&b.is_some()),
    };
    kind(a)
        .cmp(&kind(b))
        .then(status(a).cmp(&status(b)))
        .then(score(a.confidence, b.confidence))
        .then(score(a.business_language, b.business_language))
        .then(a.outdated.cmp(&b.outdated))
        .then(a.edited.cmp(&b.edited))
        .then(a.comment.cmp(&b.comment))
}

fn application(root: &Path) -> Option<Application> {
    let hashes = SourceHashes::load(root);
    let mut extensions = BTreeMap::new();
    for path in hashes.paths() {
        let extension = Path::new(path)
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        *extensions.entry(extension).or_default() += 1;
    }
    let source_files = extensions.values().sum();
    (source_files > 0).then_some(Application {
        source_files,
        extensions,
    })
}

fn cost(run: &RunUsage) -> Run {
    let mut by_model: BTreeMap<String, ModelUse> = BTreeMap::new();
    for record in run.passes.iter().flat_map(|pass| &pass.models) {
        let model = model_name(&record.model);
        let used = by_model.entry(model.clone()).or_insert_with(|| ModelUse {
            model,
            ..ModelUse::default()
        });
        used.calls += record.calls;
        used.calls_without_usage += record.calls_without_usage;
        used.prompt_tokens += record.prompt_tokens;
        used.completion_tokens += record.completion_tokens;
        used.cached_tokens += record.cached_tokens;
    }
    Run {
        wall_ms: run.wall_ms,
        models: by_model.into_values().collect(),
    }
}

/// `model`, reduced to its file name when it is a file path (FBK-13): a local model file names the
/// folders of the tester, while a provider id holds one `/` at most (`deepseek/deepseek-chat`).
fn model_name(model: &str) -> String {
    let is_path = model.starts_with(['/', '~', '.'])
        || model.contains('\\')
        || model.matches('/').count() > 1;
    if !is_path {
        return model.to_string();
    }
    model
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(model)
        .to_string()
}

#[cfg(test)]
mod tests;
