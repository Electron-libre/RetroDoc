//! The domain that gathers what no domain claimed (`uncategorized`), left out of the web
//! interface as the Markdown docs leave it out: every page of a run with such a bucket is crawled
//! from the home page, asked of the router without a socket.

use std::collections::{BTreeSet, VecDeque};
use std::path::Path;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use retrodoc_core::artifacts::{DomainCluster, DomainMap};
use retrodoc_core::model::{
    Actor, ActorKind, BusinessRule, Feature, RuleEvidence, RuleKind, SourceRef, Step, UseCase,
};
use retrodoc_docs::GeneratedDocs;
use retrodoc_render::DocLinks;
use retrodoc_web::Project;
use tower::ServiceExt;

/// The texts of the bucket's items: no page may show them.
const BUCKET_TEXTS: [&str; 4] = [
    "Read an entry",
    "Open an unread entry",
    "An entry read once stays read",
    "Night reader",
];

fn feature(slug: &str, domain: &str, name: &str) -> Feature {
    Feature {
        back_office: false,
        technical: false,
        slug: slug.into(),
        domain_slug: domain.into(),
        name: name.into(),
        description: String::new(),
        source_paths: vec![format!("app/{slug}.rb")],
        entry_points: Vec::new(),
        confidence: None,
    }
}

fn use_case(slug: &str, feature: &str, name: &str, actor: &str) -> UseCase {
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
                name: actor.into(),
                kind: ActorKind::Human,
            },
            action: String::new(),
            source_refs: vec![SourceRef {
                path: format!("app/{feature}.rb"),
                start_line: Some(1),
                end_line: Some(2),
            }],
        }],
        diagram_mermaid: None,
        confidence: None,
        narrative_check: None,
    }
}

fn rule(slug: &str, statement: &str, path: &str) -> BusinessRule {
    BusinessRule {
        slug: slug.into(),
        statement: statement.into(),
        kind: RuleKind::Validation,
        entities: Vec::new(),
        use_cases: Vec::new(),
        evidence: vec![RuleEvidence::Code {
            source: SourceRef {
                path: path.into(),
                start_line: Some(1),
                end_line: Some(2),
            },
        }],
        confidence: None,
    }
}

/// `billing` (feature `pay-invoice`, its use case and rule) and the `uncategorized` bucket
/// (feature `entry-reading`, its use case, whose only actor is `Night reader`, and its rule).
fn generated_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("app")).unwrap();
    for name in ["app/pay-invoice.rb", "app/entry-reading.rb"] {
        std::fs::write(root.join(name), "line one\nline two\n").unwrap();
    }
    retrodoc_core::artifacts::save_features(
        root,
        &[
            feature("pay-invoice", "billing", "Pay an invoice"),
            feature("entry-reading", "uncategorized", BUCKET_TEXTS[0]),
        ],
    )
    .unwrap();
    retrodoc_core::artifacts::save_use_cases(
        root,
        &[
            use_case("pay-by-card", "pay-invoice", "Pay by card", "Clerk"),
            use_case(
                "open-unread",
                "entry-reading",
                BUCKET_TEXTS[1],
                BUCKET_TEXTS[3],
            ),
        ],
    )
    .unwrap();
    retrodoc_core::artifacts::save_rules(
        root,
        &[
            rule(
                "pay-invoice-1",
                "A late invoice is charged",
                "app/pay-invoice.rb",
            ),
            rule("entry-reading-1", BUCKET_TEXTS[2], "app/entry-reading.rb"),
        ],
    )
    .unwrap();
    DomainMap {
        domains: vec![
            DomainCluster {
                slug: "billing".into(),
                name: "Billing".into(),
                paths: vec!["app/pay-invoice.rb".into()],
                ..DomainCluster::default()
            },
            DomainCluster {
                slug: "uncategorized".into(),
                name: "Uncategorized".into(),
                paths: vec!["app/entry-reading.rb".into()],
                ..DomainCluster::default()
            },
        ],
    }
    .save(root)
    .unwrap();
    dir
}

async fn get(root: &Path, path: &str) -> (StatusCode, String) {
    let response = retrodoc_web::router(
        Project::default(),
        GeneratedDocs::load(root, &[]).unwrap(),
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
    (status, String::from_utf8_lossy(&body).into_owned())
}

/// The local links of a page, `&amp;` decoded and the fragment dropped.
fn links(page: &str) -> Vec<String> {
    page.split("href=\"")
        .skip(1)
        .filter_map(|rest| rest.split_once('"').map(|(href, _)| href))
        .filter(|href| href.starts_with('/') && !href.starts_with("//"))
        .map(|href| {
            let href = href.replace("&amp;", "&");
            href.split_once('#')
                .map_or(href.clone(), |(path, _)| path.to_string())
        })
        .collect()
}

/// Crawls every page from the home page: the pages reached, each with its text, and the links
/// that answered 404.
async fn crawl(root: &Path) -> (Vec<(String, String)>, Vec<String>) {
    let mut seen = BTreeSet::from(["/".to_string()]);
    let mut queue = VecDeque::from(["/".to_string()]);
    let mut pages = Vec::new();
    let mut broken = Vec::new();
    while let Some(path) = queue.pop_front() {
        assert!(seen.len() < 500, "the crawl does not end");
        let (status, page) = get(root, &path).await;
        if status == StatusCode::NOT_FOUND {
            broken.push(path);
            continue;
        }
        if !path.starts_with("/assets/") {
            for link in links(&page) {
                if seen.insert(link.clone()) {
                    queue.push_back(link);
                }
            }
        }
        pages.push((path, page));
    }
    (pages, broken)
}

// spec: WEB-125
#[tokio::test]
async fn no_page_shows_nor_links_the_uncategorized_bucket() {
    let dir = generated_repo();
    let root = dir.path();
    let (pages, broken) = crawl(root).await;
    assert_eq!(broken, Vec::<String>::new(), "links answered 404");
    for (path, page) in &pages {
        for text in BUCKET_TEXTS {
            assert!(!page.contains(text), "{path} shows `{text}`");
        }
    }
    let seen: BTreeSet<&str> = pages.iter().map(|(path, _)| path.as_str()).collect();
    for page in [
        "/domains/billing/pay-invoice/pay-by-card",
        "/rules",
        "/actors",
        "/glossary",
        "/debt",
        "/files",
    ] {
        assert!(seen.contains(page), "the crawl never reached {page}");
    }
    assert!(
        seen.contains("/code/app/entry-reading.rb"),
        "the bucket's code stays on the debt page"
    );
    let (status, _) = get(root, "/domains/uncategorized").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, search) = get(root, "/search?q=unread+entry").await;
    assert!(!search.contains(BUCKET_TEXTS[1]), "{search}");
}

/// The texts of `billing`'s items.
const BILLING_TEXTS: [&str; 3] = ["Pay an invoice", "Pay by card", "A late invoice is charged"];

// spec: EDM-7
#[tokio::test]
async fn no_page_shows_a_feature_when_the_domains_are_missing() {
    let dir = generated_repo();
    let root = dir.path();
    std::fs::remove_file(root.join(".retrodoc/cache/domains.yaml")).unwrap();

    let (pages, broken) = crawl(root).await;

    assert_eq!(broken, Vec::<String>::new(), "links answered 404");
    for (path, page) in &pages {
        for text in BUCKET_TEXTS.iter().chain(&BILLING_TEXTS) {
            assert!(!page.contains(text), "{path} shows `{text}`");
        }
    }
    let (status, _) = get(root, "/domains/billing/pay-invoice").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

// spec: EDM-7
#[tokio::test]
async fn no_page_shows_a_feature_whose_domain_the_map_lacks() {
    let dir = generated_repo();
    let root = dir.path();
    let mut map = DomainMap::load(root).unwrap();
    map.domains.retain(|d| d.slug != "billing");
    map.domains.push(DomainCluster {
        slug: "reading".into(),
        name: "Reading".into(),
        paths: vec!["app/entry-reading.rb".into()],
        ..DomainCluster::default()
    });
    map.save(root).unwrap();
    let mut features = retrodoc_core::artifacts::load_features(root).unwrap();
    features.push(feature("read-later", "reading", "Keep for later"));
    retrodoc_core::artifacts::save_features(root, &features).unwrap();

    let (pages, broken) = crawl(root).await;

    assert_eq!(broken, Vec::<String>::new(), "links answered 404");
    for (path, page) in &pages {
        for text in BUCKET_TEXTS.iter().chain(&BILLING_TEXTS) {
            assert!(!page.contains(text), "{path} shows `{text}`");
        }
    }
    assert!(
        pages
            .iter()
            .any(|(path, _)| path == "/domains/reading/read-later"),
        "the feature of a published domain stays"
    );
}

// spec: EDM-10
#[tokio::test]
async fn the_debt_page_lists_the_files_of_the_features_left_out_with_no_domain() {
    let dir = generated_repo();
    let root = dir.path();
    std::fs::remove_file(root.join(".retrodoc/cache/domains.yaml")).unwrap();

    let (status, debt) = get(root, "/debt?kind=no_domain").await;

    assert_eq!(status, StatusCode::OK);
    for file in ["app/pay-invoice.rb", "app/entry-reading.rb"] {
        assert!(
            debt.contains(&format!("href=\"/code/{file}\"")),
            "{file} missing: {debt}"
        );
    }
}
