//! The run of the debt tests: two domains, their features and use cases saved as a run leaves
//! them, one file changed since, what its docs leave out, and the pages asked of the router
//! without a socket.
#![allow(dead_code, unreachable_pub)]

use std::path::Path;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use retrodoc_core::artifacts::{BehaviourCoverage, DomainCluster, DomainMap, SourceHashes};
use retrodoc_core::cache::hash_content;
use retrodoc_core::model::{Actor, ActorKind, ConfidenceScore, Feature, SourceRef, Step, UseCase};
use retrodoc_core::reconcile::{
    Contradiction, ItemKind, ItemVerdict, Reconciliation, SectionRef, Status,
};
use retrodoc_docs::{GeneratedDocs, Uncovered};
use retrodoc_render::DocLinks;
use retrodoc_web::Project;
use tower::ServiceExt;

pub fn score(value: f32, why: &str) -> ConfidenceScore {
    ConfidenceScore::new(value, why.to_string())
}

pub fn feature(slug: &str, domain: &str, name: &str) -> Feature {
    Feature {
        back_office: false,
        technical: false,
        slug: slug.into(),
        domain_slug: domain.into(),
        name: name.into(),
        description: String::new(),
        source_paths: vec![format!("app/{slug}.rb")],
        entry_points: Vec::new(),
        confidence: Some(score(0.9, "fine")),
    }
}

pub fn use_case(slug: &str, feature: &str, name: &str, confidence: Option<f32>) -> UseCase {
    UseCase {
        entry_points: Vec::new(),
        primary_actor: None,
        narrative: None,
        business_language: None,
        slug: slug.into(),
        feature_slug: feature.into(),
        name: name.into(),
        description: String::new(),
        steps: vec![Step {
            order: 1,
            description: "Acts".into(),
            actor: Actor {
                name: "Clerk".into(),
                kind: ActorKind::Human,
            },
            action: String::new(),
            source_refs: vec![SourceRef {
                path: format!("app/{feature}.rb"),
                start_line: Some(1),
                end_line: None,
            }],
        }],
        diagram_mermaid: None,
        confidence: confidence.map(|c| score(c, "few cited lines")),
        narrative_check: None,
    }
}

/// `billing` (feature `pay-invoice`: `Refund <script>` low at 30%, `Pay by card` not scored)
/// and `shipping` (feature `ship-order`, whose file changed since the run: `Ship` stale).
pub fn generated_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    retrodoc_core::artifacts::save_features(
        root,
        &[
            feature("pay-invoice", "billing", "Pay an invoice"),
            feature("ship-order", "shipping", "Ship an order"),
        ],
    )
    .unwrap();
    retrodoc_core::artifacts::save_use_cases(
        root,
        &[
            use_case("refund", "pay-invoice", "Refund <script>", Some(0.3)),
            use_case("pay-by-card", "pay-invoice", "Pay by card", None),
            use_case("ship", "ship-order", "Ship", Some(0.9)),
        ],
    )
    .unwrap();
    DomainMap {
        domains: ["billing", "shipping"]
            .map(|slug| DomainCluster {
                slug: slug.into(),
                name: format!("{}{}", slug[..1].to_uppercase(), &slug[1..]),
                ..DomainCluster::default()
            })
            .to_vec(),
    }
    .save(root)
    .unwrap();
    std::fs::create_dir_all(root.join("app")).unwrap();
    let mut hashes = SourceHashes::default();
    for name in ["app/pay-invoice.rb", "app/ship-order.rb"] {
        std::fs::write(root.join(name), name).unwrap();
        hashes.put(name, &hash_content(name));
    }
    hashes.save(root).unwrap();
    std::fs::write(root.join("app/ship-order.rb"), "edited").unwrap();
    dir
}

pub async fn get_in(
    lang: Option<&'static str>,
    root: &Path,
    path: &str,
    headers: &[&str],
) -> (StatusCode, String) {
    get_docs(lang, GeneratedDocs::load(root, &[]).unwrap(), path, headers).await
}

pub async fn get_docs(
    lang: Option<&'static str>,
    docs: Option<GeneratedDocs>,
    path: &str,
    headers: &[&str],
) -> (StatusCode, String) {
    let mut request = Request::get(path);
    for name in headers {
        request = request.header(*name, "true");
    }
    let project = Project {
        lang,
        ..Project::default()
    };
    let response = retrodoc_web::router(project, docs, DocLinks::default(), Vec::new())
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

pub async fn debt(root: &Path, path: &str) -> String {
    let (status, page) = get_in(None, root, path, &[]).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page
}

/// The list of the items, without the form.
pub fn list(page: &str) -> &str {
    let start = page.find("id=\"debt-list\"").expect(page);
    &page[start..]
}

/// The items of the list, one string per `<li class="debt-item">`.
pub fn items(page: &str) -> Vec<&str> {
    list(page)
        .split("<li class=\"debt-item\"")
        .skip(1)
        .collect()
}

pub fn verdict(kind: ItemKind, label: &str, name: &str, status: Status) -> ItemVerdict {
    ItemVerdict {
        kind,
        label: label.into(),
        domain: label.split('/').next().unwrap_or_default().into(),
        name: name.into(),
        entry_points: 4,
        confidence: None,
        status,
        sections: Vec::new(),
        contradictions: Vec::new(),
    }
}

/// The run of [`generated_repo`] with what its docs leave out: a use case `README.md` contradicts,
/// an undocumented rule and feature, files and an entry point no doc covers.
pub fn uncovered_docs(root: &Path) -> GeneratedDocs {
    let mut refund = verdict(
        ItemKind::UseCase,
        "billing/pay-invoice/refund",
        "Refund <script>",
        Status::Contradicted,
    );
    refund.contradictions = vec![Contradiction {
        section: SectionRef::parse("README.md#Refunds and returns"),
        doc_states: "Refunds within 60 days".into(),
        item_states: "Refunds within 30 days".into(),
    }];
    let paths = |paths: &[&str]| paths.iter().map(Into::into).collect::<Vec<_>>();
    for file in ["lib/c.rb", "app/a.rb", "app/b.rb"] {
        std::fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
        std::fs::write(root.join(file), "puts 1\n").unwrap();
    }
    GeneratedDocs::load(root, &[])
        .unwrap()
        .unwrap()
        .with_uncovered(Uncovered {
            reconciliation: Some(Reconciliation {
                items: vec![
                    refund,
                    verdict(
                        ItemKind::Rule,
                        "billing/pay-invoice/pay-invoice-1",
                        "Paid within 30 days",
                        Status::Undocumented,
                    ),
                    ItemVerdict {
                        entry_points: 1,
                        ..verdict(ItemKind::Feature, "?/gone", "Gone", Status::Undocumented)
                    },
                ],
            }),
            no_domain: Vec::new(),
            skipped: Vec::new(),
            coverage: Some(BehaviourCoverage {
                unplaced_entry_points: vec!["app/a.rb#purge".into()],
                technical_support: paths(&["app/a.rb", "app/b.rb", "lib/c.rb"]),
                ..BehaviourCoverage::default()
            }),
        })
}

pub async fn uncovered_page(root: &Path, path: &str) -> String {
    let (status, page) = get_docs(None, Some(uncovered_docs(root)), path, &[]).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page
}
