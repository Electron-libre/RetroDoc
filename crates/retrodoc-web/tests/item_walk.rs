//! A reader walking from a domain to its feature then to its use case, asked of the router without a socket over
//! the artifacts a run leaves in `.retrodoc/cache/`.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use retrodoc_core::artifacts::{DomainCluster, DomainMap};
use retrodoc_core::model::{Actor, ActorKind, BusinessRule, Feature, RuleKind, Step, UseCase};
use retrodoc_docs::GeneratedDocs;
use retrodoc_render::DocLinks;
use tower::ServiceExt;

/// A run over `billing`: the feature `pay-invoice`, its use case `pay-by-card` with a narrative and a step, and a
/// rule of the feature.
fn generated_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let feature = Feature {
        back_office: false,
        technical: false,
        slug: "pay-invoice".into(),
        domain_slug: "billing".into(),
        name: "Pay an invoice".into(),
        description: "The customer settles what is due".into(),
        source_paths: Vec::new(),
        entry_points: Vec::new(),
        confidence: None,
    };
    retrodoc_core::artifacts::save_features(root, &[feature]).unwrap();
    let use_case = UseCase {
        slug: "pay-by-card".into(),
        feature_slug: "pay-invoice".into(),
        name: "Pay by card".into(),
        description: "The customer pays by card".into(),
        steps: vec![Step {
            order: 1,
            description: "Fills the card form".into(),
            actor: Actor {
                name: "Customer".into(),
                kind: ActorKind::Human,
            },
            action: "Submits the card".into(),
            source_refs: Vec::new(),
        }],
        entry_points: Vec::new(),
        primary_actor: Some("Customer".into()),
        narrative: Some("The customer pays the invoice **with a card**.".into()),
        business_language: None,
        diagram_mermaid: None,
        confidence: None,
        narrative_check: None,
    };
    retrodoc_core::artifacts::save_use_cases(root, &[use_case]).unwrap();
    let rule = BusinessRule {
        slug: "pay-invoice-1".into(),
        statement: "An invoice is paid within 30 days".into(),
        kind: RuleKind::Limit,
        entities: Vec::new(),
        use_cases: vec!["pay-by-card".into()],
        evidence: Vec::new(),
        confidence: None,
    };
    retrodoc_core::artifacts::save_rules(root, &[rule]).unwrap();
    DomainMap {
        domains: vec![DomainCluster {
            slug: "billing".into(),
            name: "Billing".into(),
            description: "Invoices and payments".into(),
            ..DomainCluster::default()
        }],
    }
    .save(root)
    .unwrap();
    dir
}

async fn page(root: &std::path::Path, path: &str) -> String {
    let docs = GeneratedDocs::load(root, &[]).unwrap();
    let response = retrodoc_web::router(
        retrodoc_web::Project {
            lang: Some("en"),
            ..retrodoc_web::Project::default()
        },
        docs,
        DocLinks::default(),
        Vec::new(),
    )
    .oneshot(Request::get(path).body(Body::empty()).unwrap())
    .await
    .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let page = String::from_utf8(body.to_vec()).unwrap();
    assert_eq!(status, StatusCode::OK, "{path}: {page}");
    page
}

/// The content of the page, without the tree every page shows.
fn main_of(page: &str) -> &str {
    let start = page.find("<main>").expect(page);
    &page[start..page.find("</main>").expect(page)]
}

/// The `href` of the first link of `page` whose text is `label`.
fn href_of<'a>(page: &'a str, label: &str) -> &'a str {
    let at = page
        .find(&format!("\">{label}</a>"))
        .unwrap_or_else(|| panic!("no link {label:?} in {page}"));
    let start = page[..at].rfind("href=\"").unwrap() + "href=\"".len();
    let href = &page[start..at];
    &href[..href.find('"').unwrap_or(href.len())]
}

/// Asserts each of `parts` is in `text`, each after the one before.
fn assert_in_order(text: &str, parts: &[&str]) {
    let mut from = 0;
    for part in parts {
        let at = text[from..]
            .find(part)
            .unwrap_or_else(|| panic!("{part:?} missing after byte {from} of {text}"));
        from += at + part.len();
    }
}

// spec: WIT-H1
#[tokio::test]
async fn a_reader_follows_a_domain_to_its_feature_then_its_use_case() {
    let repo = generated_repo();
    let root = repo.path();
    let domain = page(root, "/domains/billing").await;
    assert_in_order(
        main_of(&domain),
        &[
            "<h1>Billing</h1>",
            "Invoices and payments",
            "Pay an invoice",
        ],
    );

    let feature_path = href_of(main_of(&domain), "Pay an invoice").to_owned();
    let feature = page(root, &feature_path).await;
    assert_in_order(
        main_of(&feature),
        &[
            "<h1>Pay an invoice</h1>",
            "The customer settles what is due",
            "Pay by card",
            "An invoice is paid within 30 days",
        ],
    );

    let use_case_path = href_of(main_of(&feature), "Pay by card").to_owned();
    let use_case = page(root, &use_case_path).await;
    assert_in_order(
        main_of(&use_case),
        &[
            "<h1>Pay by card</h1>",
            "The customer pays by card",
            "<strong>with a card</strong>",
            "An invoice is paid within 30 days",
            "Submits the card",
        ],
    );
    let start = use_case.find("<nav class=\"crumbs\"").expect(&use_case);
    let crumbs = &use_case[start..start + use_case[start..].find("</nav>").unwrap()];
    assert_in_order(
        crumbs,
        &[
            "href=\"/\"",
            "href=\"/domains/billing\"",
            &format!("href=\"{feature_path}\""),
        ],
    );
}
