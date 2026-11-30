use retrodoc_core::artifacts::usage::{record_run, ModelRecord, PassRecord, RunUsage};
use retrodoc_core::artifacts::Glossary;
use retrodoc_core::model::{ConfidenceScore, Domain, Feature, UseCase};

use super::*;
use crate::edits::{Edit, Edits, Fields};

/// Every text of the fixture that names the application: none may reach the feedback.
const SECRETS: [&str; 12] = [
    "zanzibar",
    "Zanzibar",
    "quokka",
    "Quokka",
    "Narrative of the quokka",
    "Description of zanzibar",
    "secret comment",
    "Alice Secretname",
    "Bob Hiddenname",
    "Edited quokka name",
    "app/zanzibar",
    "/home/alice",
];

fn score(value: f32) -> ConfidenceScore {
    ConfidenceScore::new(value, Some("rationale of zanzibar".into()))
}

fn docs() -> GeneratedDocs {
    let domains = vec![Domain {
        slug: "zanzibar".into(),
        name: "Zanzibar billing".into(),
        description: "Description of zanzibar".into(),
        confidence: Some(score(0.9)),
    }];
    let features = ["quokka-pay", "quokka-refund"]
        .map(|slug| Feature {
            back_office: false,
            technical: false,
            slug: slug.into(),
            domain_slug: "zanzibar".into(),
            name: format!("Quokka {slug}"),
            description: "Description of zanzibar".into(),
            source_paths: vec!["app/zanzibar/pay.rb".into()],
            entry_points: Vec::new(),
            confidence: Some(score(0.4)),
        })
        .to_vec();
    let use_cases = vec![UseCase {
        entry_points: Vec::new(),
        primary_actor: Some("Quokka keeper".into()),
        narrative: Some("Narrative of the quokka".into()),
        business_language: Some(score(0.756)),
        slug: "quokka-pays".into(),
        feature_slug: "quokka-pay".into(),
        name: "Quokka pays".into(),
        description: "Description of zanzibar".into(),
        steps: Vec::new(),
        diagram_mermaid: None,
        confidence: Some(score(0.333)),
        narrative_check: None,
    }];
    GeneratedDocs::new(domains, features, use_cases, Glossary::default(), &[])
}

fn review(docs: &GeneratedDocs, section: Section, status: Status, up_to_date: bool) -> Review {
    Review {
        fingerprint: if up_to_date {
            reviews::fingerprint(docs, &section).unwrap()
        } else {
            "an older fingerprint".into()
        },
        section,
        status,
        comment: "secret comment on Zanzibar".into(),
        author: Some("Alice Secretname".into()),
        reviewed_at: "2026-11-30T10:00:00Z".into(),
        files: BTreeMap::from([("app/zanzibar/pay.rb".into(), "h".into())]),
    }
}

/// The fixture reviewed: the domain validated, a feature wrong and outdated, the use case to
/// review and edited, and a review of a section the docs no longer hold.
fn reviewed_docs() -> (GeneratedDocs, Reviews) {
    let mut edits = Edits::default();
    edits.set(Edit {
        section: Section::new(SectionKind::Feature, "quokka-refund"),
        fields: Fields {
            name: Some("Edited quokka name".into()),
            ..Fields::default()
        },
        author: Some("Bob Hiddenname".into()),
        edited_at: "2026-11-30T09:00:00Z".into(),
        fingerprint: "f".into(),
        files: BTreeMap::new(),
        field_bases: BTreeMap::new(),
    });
    let docs = docs().with_edits(edits);
    let mut reviews = Reviews::default();
    for review in [
        review(
            &docs,
            Section::new(SectionKind::Domain, "zanzibar"),
            Status::Validated,
            true,
        ),
        review(
            &docs,
            Section::new(SectionKind::Feature, "quokka-pay"),
            Status::Wrong,
            false,
        ),
        review(
            &docs,
            Section::use_case("quokka-pay", "quokka-pays"),
            Status::ToReview,
            true,
        ),
    ] {
        reviews.set(review);
    }
    let mut gone = review(
        &docs,
        Section::new(SectionKind::Feature, "quokka-pay"),
        Status::Wrong,
        true,
    );
    gone.section = Section::new(SectionKind::Feature, "zanzibar-gone");
    reviews.set(gone);
    (docs, reviews)
}

fn counts(kind: &'static str, sections: usize, reviewed: [usize; 6]) -> KindCounts {
    let [reviewed, validated, wrong, to_review, outdated, edited] = reviewed;
    KindCounts {
        kind,
        sections,
        reviewed,
        validated,
        wrong,
        to_review,
        outdated,
        edited,
    }
}

// spec: FBK-3 (internal: counted from the read model; the command only writes it, FBK-H1)
#[test]
fn the_reviews_and_edits_of_the_sections_held_are_counted_per_kind() {
    let (docs, reviews) = reviewed_docs();

    let feedback = feedback(&docs, &reviews, false);

    assert_eq!(
        feedback.sections,
        [
            counts("domain", 1, [1, 1, 0, 0, 0, 0]),
            counts("feature", 2, [1, 0, 1, 0, 1, 1]),
            counts("use_case", 1, [1, 0, 0, 1, 0, 0]),
        ]
    );
}

// spec: FBK-4 (internal: the rows are built from the read model; the command only writes them, FBK-H1)
#[test]
fn each_review_of_a_section_held_is_a_row_with_the_scores_of_its_section() {
    let (docs, reviews) = reviewed_docs();

    let feedback = feedback(&docs, &reviews, false);

    let row = |kind, status, outdated, confidence, business_language| ReviewRow {
        kind,
        status,
        outdated,
        edited: false,
        confidence: Some(confidence),
        business_language,
        comment: None,
    };
    assert_eq!(
        feedback.reviews,
        [
            row("domain", Status::Validated, false, 0.9, None),
            row("feature", Status::Wrong, true, 0.4, None),
            row("use_case", Status::ToReview, false, 0.33, Some(0.76)),
        ]
    );
}

// spec: FBK-3, FBK-4 (internal: the edge case of no review, read model side)
#[test]
fn no_review_gives_zero_counts_and_no_row() {
    let feedback = feedback(&docs(), &Reviews::default(), false);

    assert_eq!(feedback.reviews, []);
    assert!(feedback
        .sections
        .iter()
        .all(|c| c.reviewed == 0 && c.edited == 0));
    assert_eq!(feedback.sections[1].sections, 2);
}

// spec: FBK-7 (internal: a fixture of known names, every field of the feedback serialized)
#[test]
fn the_feedback_names_nothing_of_the_application() {
    let (docs, reviews) = reviewed_docs();
    let dir = tempfile::Builder::new()
        .prefix("zanzibar")
        .tempdir()
        .unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join(".retrodoc/cache")).unwrap();
    ["app/zanzibar/pay.rb", "app/quokka.rb"]
        .into_iter()
        .map(|path| (path.to_string(), "h".to_string()))
        .collect::<SourceHashes>()
        .save(root)
        .unwrap();
    record_run(
        root,
        generate_run(&["/home/alice/zanzibar/models/qwen.gguf"]),
    )
    .unwrap();

    let json =
        serde_json::to_string(&feedback(&docs.with_repo_root(root), &reviews, false)).unwrap();

    for secret in SECRETS {
        assert!(!json.contains(secret), "{secret} in {json}");
    }
    assert!(!json.contains(&root.display().to_string()));
}

// spec: FBK-8 (internal: the rows are built from the read model; the command only writes them, FBK-H2)
#[test]
fn the_comments_are_given_only_when_asked() {
    let (docs, reviews) = reviewed_docs();

    let with = feedback(&docs, &reviews, true);
    let without = feedback(&docs, &reviews, false);

    assert!(with
        .reviews
        .iter()
        .all(|r| r.comment.as_deref() == Some("secret comment on Zanzibar")));
    assert!(without.reviews.iter().all(|r| r.comment.is_none()));
    assert!(!serde_json::to_string(&without).unwrap().contains("comment"));
}

// spec: FBK-12 (internal: the order of rows of equal kind, which a fixture through the binary can't vary cheaply)
#[test]
fn the_rows_are_sorted_by_kind_status_and_scores_not_by_section() {
    let row = |kind, status, confidence| ReviewRow {
        kind,
        status,
        outdated: false,
        edited: false,
        confidence,
        business_language: None,
        comment: None,
    };
    let mut rows = vec![
        row("use_case", Status::Validated, Some(0.1)),
        row("feature", Status::ToReview, Some(0.1)),
        row("feature", Status::Validated, Some(0.8)),
        row("feature", Status::Validated, None),
        row("feature", Status::Validated, Some(0.2)),
        row("domain", Status::Wrong, Some(0.5)),
    ];

    rows.sort_by(row_order);

    assert_eq!(
        rows,
        [
            row("domain", Status::Wrong, Some(0.5)),
            row("feature", Status::Validated, None),
            row("feature", Status::Validated, Some(0.2)),
            row("feature", Status::Validated, Some(0.8)),
            row("feature", Status::ToReview, Some(0.1)),
            row("use_case", Status::Validated, Some(0.1)),
        ]
    );
}

fn generate_run(models: &[&str]) -> RunUsage {
    let model = |name: &str| ModelRecord {
        model: name.into(),
        calls: 2,
        calls_without_usage: 1,
        prompt_tokens: 100,
        completion_tokens: 10,
        cached_tokens: 50,
    };
    RunUsage {
        command: "generate".into(),
        finished_at: "2026-11-30T10:00:00Z".into(),
        wall_ms: 5000,
        passes: ["roles", "features"]
            .map(|name| PassRecord {
                name: name.into(),
                wall_ms: 2500,
                models: models.iter().map(|m| model(m)).collect(),
                unparseable: 0,
                skipped: 0,
            })
            .to_vec(),
        estimate: None,
    }
}

// spec: FBK-5, FBK-6, FBK-13 (internal: the size and the tokens are read from artifacts only a `generate` with an LLM writes)
#[test]
fn the_size_and_the_tokens_of_the_last_generate_are_given() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join(".retrodoc/cache")).unwrap();
    ["a/x.rb", "a/y.RB", "b/z.erb", "Gemfile"]
        .into_iter()
        .map(|path| (path.to_string(), "h".to_string()))
        .collect::<SourceHashes>()
        .save(root)
        .unwrap();
    record_run(
        root,
        generate_run(&["deepseek/deepseek-chat", "/models/qwen.gguf"]),
    )
    .unwrap();
    let mut roles = generate_run(&["other"]);
    roles.command = "roles".into();
    record_run(root, roles).unwrap();

    let feedback = feedback(&docs().with_repo_root(root), &Reviews::default(), false);

    let application = feedback.application.unwrap();
    assert_eq!(application.source_files, 4);
    assert_eq!(
        application.extensions,
        BTreeMap::from([(String::new(), 1), ("erb".into(), 1), ("rb".into(), 2)])
    );
    let run = feedback.run.unwrap();
    assert_eq!(run.wall_ms, 5000);
    let used = |model: &str| ModelUse {
        model: model.into(),
        calls: 4,
        calls_without_usage: 2,
        prompt_tokens: 200,
        completion_tokens: 20,
        cached_tokens: 100,
    };
    assert_eq!(
        run.models,
        [used("deepseek/deepseek-chat"), used("qwen.gguf")]
    );
}

// spec: FBK-13 (internal: the names a local server can record, which a fake LLM of the tests does not take)
#[test]
fn a_model_named_by_a_file_path_is_reduced_to_its_file_name() {
    for (model, name) in [
        ("/home/me/models/qwen.gguf", "qwen.gguf"),
        ("~/clients/bank/qwen.gguf", "qwen.gguf"),
        ("./models/qwen.gguf", "qwen.gguf"),
        ("models/clients/qwen.gguf", "qwen.gguf"),
        ("C:\\models\\qwen.gguf", "qwen.gguf"),
        ("deepseek/deepseek-chat", "deepseek/deepseek-chat"),
        ("qwen3:8b", "qwen3:8b"),
    ] {
        assert_eq!(model_name(model), name, "{model}");
    }
}

// spec: FBK-16 (internal: the artifacts missing, read model side; the command's success is FBK-H1)
#[test]
fn no_source_hashes_nor_generate_leaves_the_size_and_the_run_out() {
    let dir = tempfile::tempdir().unwrap();

    let feedback = feedback(
        &docs().with_repo_root(dir.path()),
        &Reviews::default(),
        false,
    );

    assert_eq!(feedback.application, None);
    assert_eq!(feedback.run, None);
    let json = serde_json::to_value(&feedback).unwrap();
    assert!(json["application"].is_null() && json["run"].is_null());
}
