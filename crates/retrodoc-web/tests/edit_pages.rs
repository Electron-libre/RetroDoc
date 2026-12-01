//! The human edits of the sections on their pages, asked of the router without a socket over the
//! artifacts a run leaves in `.retrodoc/cache/` and the edits of `.retrodoc/edits.json`.

use std::path::Path;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use retrodoc_core::artifacts::{DomainCluster, DomainMap};
use retrodoc_core::model::{Feature, UseCase};
use retrodoc_docs::edits::{self, Edit, Fields};
use retrodoc_docs::reviews::{self, Section, SectionKind, Status};
use retrodoc_docs::{ExistingDoc, GeneratedDocs};
use retrodoc_render::DocLinks;
use retrodoc_web::Project;
use tower::ServiceExt;

fn feature(slug: &str) -> Feature {
    Feature {
        back_office: false,
        technical: false,
        slug: slug.into(),
        domain_slug: "billing".into(),
        name: format!("Feature {slug}"),
        description: format!("What {slug} does"),
        source_paths: Vec::new(),
        entry_points: Vec::new(),
        confidence: None,
    }
}

fn use_case(narrative: &str) -> UseCase {
    UseCase {
        slug: "pay-by-card".into(),
        feature_slug: "pay-invoice".into(),
        name: "Pay by card".into(),
        description: String::new(),
        steps: Vec::new(),
        entry_points: Vec::new(),
        primary_actor: None,
        narrative: Some(narrative.into()),
        business_language: None,
        diagram_mermaid: None,
        confidence: None,
        narrative_check: None,
    }
}

/// A git repository of `user.name` `Ada` holding a run over `billing`: the features
/// `pay-invoice` (the use case `pay-by-card`) and `refund`.
fn generated_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for args in [&["init", "-q"][..], &["config", "user.name", "Ada"]] {
        let status = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .status()
            .unwrap();
        assert!(status.success());
    }
    retrodoc_core::artifacts::save_features(root, &[feature("pay-invoice"), feature("refund")])
        .unwrap();
    retrodoc_core::artifacts::save_use_cases(root, &[use_case("The clerk takes the card.")])
        .unwrap();
    DomainMap {
        domains: vec![DomainCluster {
            slug: "billing".into(),
            name: "Billing".into(),
            ..DomainCluster::default()
        }],
    }
    .save(root)
    .unwrap();
    dir
}

fn edit(root: &Path, section: &Section, fields: Fields) -> Edit {
    let docs = GeneratedDocs::load(root, &[]).unwrap().unwrap();
    edits::record(root, &docs, section, fields).unwrap()
}

/// The router over the run of `root`, its docs written under `docs/`, the collected docs
/// `guide.md`, `docs/manual.md` and `docs/my guide.md`.
fn app(root: &Path, project: Project) -> axum::Router {
    let links = DocLinks {
        docs_dir: "docs".into(),
        ..DocLinks::default()
    };
    let collected = ["guide.md", "docs/manual.md", "docs/my guide.md"]
        .map(|path| ExistingDoc {
            path: path.into(),
            content: "# Guide\n".into(),
        })
        .to_vec();
    retrodoc_web::router(
        project,
        GeneratedDocs::load(root, &[]).unwrap(),
        links,
        collected,
    )
}

async fn get(root: &Path, path: &str) -> String {
    let project = Project {
        lang: Some("en"),
        ..Project::default()
    };
    let response = app(root, project)
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let page = String::from_utf8(body.to_vec()).unwrap();
    assert_eq!(status, StatusCode::OK, "{page}");
    page
}

/// The edit block of a section page, `None` when it has none.
fn edit_block(page: &str) -> Option<&str> {
    let start = page.find("<section class=\"edit\"")?;
    let end = start + page[start..].find("</section>").unwrap();
    Some(&page[start..end])
}

// spec: WIT-7
#[tokio::test]
async fn the_page_of_an_edited_section_says_it_holds_a_human_edit() {
    let repo = generated_repo();
    let root = repo.path();
    let fields = Fields {
        name: Some("Settle an invoice".into()),
        description: Some("Pays what is due.".into()),
        ..Fields::default()
    };
    let saved = edit(
        root,
        &Section::new(SectionKind::Feature, "pay-invoice"),
        fields,
    );

    let page = get(root, "/domains/billing/pay-invoice").await;

    let block = edit_block(&page).unwrap_or_else(|| panic!("no edit block in {page}"));
    assert!(block.contains("Human edit"), "{block}");
    assert!(block.contains("name, description"), "{block}");
    assert!(
        block.contains(&format!("by Ada, {}", saved.edited_at)),
        "{block}"
    );
    assert!(!block.contains("Outdated edit"), "{block}");
    assert!(
        page.find("<section class=\"edit\"").unwrap()
            < page.find("<section class=\"review\"").unwrap(),
        "the edit before the review: {page}"
    );
    assert!(page.contains("<h1>Settle an invoice</h1>"), "{page}");
    let refund = get(root, "/domains/billing/refund").await;
    assert_eq!(edit_block(&refund), None, "{refund}");
}

// spec: WIT-H2
#[tokio::test]
async fn the_page_of_a_use_case_shows_its_edit_then_its_review() {
    let repo = generated_repo();
    let root = repo.path();
    let section = Section::new(SectionKind::UseCase, "pay-invoice/pay-by-card");
    let fields = Fields {
        narrative: Some("The clerk scans the card.".into()),
        ..Fields::default()
    };
    edit(root, &section, fields);
    let docs = GeneratedDocs::load(root, &[]).unwrap().unwrap();
    reviews::record(root, &docs, &section, Status::Wrong, "Misses the refunds").unwrap();

    let page = get(root, "/domains/billing/pay-invoice/pay-by-card").await;

    let block = edit_block(&page).unwrap_or_else(|| panic!("no edit block in {page}"));
    assert!(block.contains("Human edit"), "{block}");
    assert!(block.contains("narrative"), "{block}");
    assert!(block.contains("by Ada"), "{block}");
    let start = page.find("<section class=\"review\"").expect(&page);
    let review = &page[start..start + page[start..].find("</section>").unwrap()];
    assert!(review.contains(">Wrong</span>"), "{review}");
    assert!(review.contains("Misses the refunds"), "{review}");
    assert!(review.contains("Ada"), "{review}");
    assert!(
        page.find("<section class=\"edit\"").unwrap() < start,
        "the edit before the review: {page}"
    );
    assert!(page.contains("The clerk scans the card."), "{page}");
}

// spec: WIT-22
// spec: WIT-8
#[tokio::test]
async fn an_outdated_edit_is_flagged_with_the_new_generated_text() {
    let repo = generated_repo();
    let root = repo.path();
    let fields = Fields {
        narrative: Some("The manager <b>approves</b> the card.".into()),
        ..Fields::default()
    };
    edit(
        root,
        &Section::use_case("pay-invoice", "pay-by-card"),
        fields,
    );
    retrodoc_core::artifacts::save_use_cases(root, &[use_case("The clerk scans the card.")])
        .unwrap();

    let page = get(root, "/domains/billing/pay-invoice/pay-by-card").await;

    let block = edit_block(&page).unwrap_or_else(|| panic!("no edit block in {page}"));
    assert!(
        block.contains("Outdated edit: section rewritten since the edit"),
        "{block}"
    );
    assert!(block.contains("Generated by the last run"), "{block}");
    assert!(
        block.contains("<dd><div class=\"narrative\"><p>The clerk scans the card.</p>"),
        "the generated narrative rendered as the page renders it: {block}"
    );
    assert!(
        page.contains(
            "<div class=\"narrative\"><p>The manager &lt;b&gt;approves&lt;/b&gt; the card."
        ),
        "the edited narrative shown, escaped: {page}"
    );
    assert_eq!(
        page.matches("The clerk scans the card.").count(),
        1,
        "{page}"
    );
}

/// What the router answered a `POST`.
struct Answer {
    status: StatusCode,
    body: String,
}

async fn post(root: &Path, path: &str, form: &str, htmx: bool) -> Answer {
    let mut request = Request::post(path)
        .header("host", "127.0.0.1:8730")
        .header("origin", "http://127.0.0.1:8730")
        .header("content-type", "application/x-www-form-urlencoded");
    if htmx {
        request = request.header("hx-request", "true");
    }
    let response = app(root, Project::default())
        .oneshot(request.body(Body::from(form.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    Answer {
        status,
        body: String::from_utf8(body.to_vec()).unwrap(),
    }
}

/// The edits saved, as the store loads them.
fn saved(root: &Path) -> Vec<(Section, Fields)> {
    edits::load(root)
        .unwrap()
        .edits()
        .iter()
        .map(|e| (e.section.clone(), e.fields.clone()))
        .collect()
}

/// The form of a section page (`specs/section-form.md`).
fn form_block(page: &str) -> &str {
    let start = page
        .find("<section class=\"review\"")
        .unwrap_or_else(|| panic!("no form in {page}"));
    let end = start + page[start..].find("</section>").unwrap();
    &page[start..end]
}

const USE_CASE: &str = "/domains/billing/pay-invoice/pay-by-card";
const FEATURE: &str = "/domains/billing/pay-invoice";
const PREVIEW: &str = "/preview/domains/billing/pay-invoice/pay-by-card";

// spec: WEB-84
#[tokio::test]
async fn an_edit_from_another_site_is_refused() {
    let repo = generated_repo();
    let root = repo.path();
    let request = Request::post(FEATURE)
        .header("host", "127.0.0.1:8730")
        .header("origin", "http://evil.example")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("name=X"))
        .unwrap();
    let docs = GeneratedDocs::load(root, &[]).unwrap();
    let response = retrodoc_web::router(Project::default(), docs, DocLinks::default(), Vec::new())
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(saved(root), Vec::new());
}

// spec: WIT-22
#[tokio::test]
async fn the_generated_text_is_folded_under_an_edit_that_is_not_outdated() {
    let repo = generated_repo();
    let root = repo.path();
    edit(
        root,
        &Section::new(SectionKind::Feature, "pay-invoice"),
        Fields {
            name: Some("Settle an invoice".into()),
            ..Fields::default()
        },
    );

    let page = get(root, FEATURE).await;

    let block = edit_block(&page).unwrap_or_else(|| panic!("no edit block in {page}"));
    assert!(
        block.contains(
            "<details class=\"generated\">\n<summary>Generated by the last run</summary>"
        ),
        "folded: {block}"
    );
    assert!(block.contains("<dd>Feature pay-invoice</dd>"), "{block}");

    let mut rewritten = feature("pay-invoice");
    rewritten.name = "Pay the invoice".into();
    retrodoc_core::artifacts::save_features(root, &[rewritten, feature("refund")]).unwrap();
    let page = get(root, FEATURE).await;
    let block = edit_block(&page).unwrap_or_else(|| panic!("no edit block in {page}"));
    assert!(
        block.contains("<details class=\"generated\" open>"),
        "unfolded when outdated: {block}"
    );
    assert!(block.contains("<dd>Pay the invoice</dd>"), "{block}");
}

// spec: WIT-23
#[tokio::test]
async fn the_lists_mark_an_edited_section() {
    let repo = generated_repo();
    let root = repo.path();
    let mark = "<span class=\"badge edited\">edited</span>";
    let unedited = get(root, "/domains/billing").await;
    assert!(!unedited.contains(mark), "{unedited}");
    edit(
        root,
        &Section::new(SectionKind::Feature, "pay-invoice"),
        Fields {
            description: Some("Pays what is due.".into()),
            ..Fields::default()
        },
    );
    edit(
        root,
        &Section::use_case("pay-invoice", "pay-by-card"),
        Fields {
            narrative: Some("The manager approves.".into()),
            ..Fields::default()
        },
    );
    edit(
        root,
        &Section::new(SectionKind::Domain, "billing"),
        Fields {
            name: Some("Invoicing".into()),
            ..Fields::default()
        },
    );

    let domain = get(root, "/domains/billing").await;
    let row = |page: &str, href: &str| {
        // The last link: the first ones are those of the tree of every page (WEB-5).
        let start = page
            .rfind(&format!("<li><a href=\"{href}\">"))
            .unwrap_or_else(|| panic!("no row {href} in {page}"));
        let end = start + page[start..].find("</li>").unwrap();
        page[start..end].to_string()
    };
    assert!(row(&domain, FEATURE).contains(mark), "{domain}");
    assert!(
        !row(&domain, "/domains/billing/refund").contains(mark),
        "{domain}"
    );
    let feature = get(root, FEATURE).await;
    assert!(row(&feature, USE_CASE).contains(mark), "{feature}");
    let home = get(root, "/").await;
    let card = &home[home.find("id=\"domain-billing\"").unwrap()..];
    let card = &card[..card.find("</article>").unwrap()];
    assert!(card.contains(mark), "{card}");
}

/// Every file under `dir` with its content, sorted by path.
fn files_under(dir: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let content = std::fs::read(&path).unwrap();
                files.push((path, content));
            }
        }
    }
    files.sort();
    files
}

/// The preview of the form of a section page, `None` when it has none.
fn preview_block(page: &str) -> Option<&str> {
    let start = page.find("<div class=\"preview narrative\"")?;
    Some(&page[start..start + page[start..].find("</div>").unwrap()])
}

// spec: WIT-24
#[tokio::test]
async fn the_form_of_a_use_case_previews_its_narrative_as_it_is_typed() {
    let repo = generated_repo();
    let root = repo.path();
    edit(
        root,
        &Section::use_case("pay-invoice", "pay-by-card"),
        Fields {
            narrative: Some("The clerk takes **the card**.".into()),
            ..Fields::default()
        },
    );

    let page = get(root, USE_CASE).await;
    let form = form_block(&page);
    let preview = preview_block(form).unwrap_or_else(|| panic!("no preview in {form}"));
    assert!(
        preview.contains("<p>The clerk takes <strong>the card</strong>.</p>"),
        "{preview}"
    );
    let field = form
        .split("<textarea")
        .map(|tag| &tag[..tag.find('>').unwrap_or(tag.len())])
        .find(|tag| tag.contains("name=\"narrative\""))
        .unwrap_or_else(|| panic!("no narrative field in {form}"));
    for attribute in [
        "hx-post=\"/preview/domains/billing/pay-invoice/pay-by-card\"",
        "hx-trigger=\"input changed delay:500ms\"",
        "hx-target=\"#narrative-preview\"",
        "hx-swap=\"innerHTML\"",
    ] {
        assert!(field.contains(attribute), "{attribute} in {field}");
    }
    assert!(form.contains("id=\"narrative-preview\""), "{form}");

    for other in [FEATURE, "/domains/billing"] {
        let page = get(root, other).await;
        assert!(preview_block(form_block(&page)).is_none(), "{page}");
        assert!(!form_block(&page).contains("/preview"), "{page}");
    }
}

// spec: WIT-25
#[tokio::test]
async fn the_preview_renders_the_narrative_sent_and_writes_nothing() {
    let repo = generated_repo();
    let root = repo.path();
    let before = files_under(root);

    let answer = post(
        root,
        PREVIEW,
        "name=Pay&narrative=Pays+**by+card**.+Then+%3Cscript%3Ealert(1)%3C%2Fscript%3E+%5Bx%5D(javascript%3Aalert(1))",
        true,
    )
    .await;

    assert_eq!(answer.status, StatusCode::OK, "{}", answer.body);
    assert_eq!(
        answer.body,
        "<p>Pays <strong>by card</strong>. Then &lt;script&gt;alert(1)&lt;/script&gt; x</p>\n"
    );
    for empty in ["narrative=", "narrative=+%0D%0A", "name=Pay"] {
        let answer = post(root, PREVIEW, empty, true).await;
        assert_eq!(
            (answer.status, answer.body.as_str()),
            (StatusCode::OK, ""),
            "{empty}"
        );
    }
    for unknown in [
        "/preview/domains/billing/pay-invoice/pay-by-cash",
        "/preview/domains/billing/refund/pay-by-card",
        "/preview/domains/shipping/pay-invoice/pay-by-card",
    ] {
        let answer = post(root, unknown, "narrative=x", true).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{unknown}");
    }
    assert_eq!(files_under(root), before);
}

// spec: SFM-5
#[tokio::test]
async fn the_back_button_asks_for_a_confirmation() {
    let repo = generated_repo();
    let root = repo.path();
    edit(
        root,
        &Section::new(SectionKind::Feature, "pay-invoice"),
        Fields {
            description: Some("Pays what is due.".into()),
            ..Fields::default()
        },
    );
    let page = get(root, FEATURE).await;
    let form = form_block(&page);
    let start = form.find("value=\"revert\"").expect(form);
    let button = &form[start..start + form[start..].find('>').unwrap()];
    assert!(
        button.contains("data-confirm=\"Remove the edit and show the generated text again?\""),
        "{button}"
    );
    // The form sends it, so the indicator and the disabled buttons of the form apply.
    assert!(!button.contains("hx-post"), "{button}");
}

// spec: WIT-26
#[tokio::test]
async fn the_headings_of_a_narrative_sit_under_its_section_with_no_id() {
    let repo = generated_repo();
    let root = repo.path();
    let narrative =
        "# Paying\n\nThe clerk takes the card.\n\n## Refusal\n\nIt is refused.\n\n#### Detail";
    edit(
        root,
        &Section::use_case("pay-invoice", "pay-by-card"),
        Fields {
            narrative: Some(narrative.into()),
            ..Fields::default()
        },
    );
    let expected = ["<h3>Paying</h3>", "<h4>Refusal</h4>", "<h6>Detail</h6>"];

    let page = get(root, USE_CASE).await;
    // The last one: the generated text of the edit comes first.
    let start = page.rfind("<div class=\"narrative\">").expect(&page);
    let body = &page[start..start + page[start..].find("</div>").unwrap()];
    let preview = preview_block(form_block(&page)).expect(&page);
    for rendered in [body, preview] {
        for heading in expected {
            assert!(rendered.contains(heading), "{heading} in {rendered}");
        }
    }
    assert!(!page.contains("id=\"paying\""), "{page}");

    let answer = post(
        root,
        PREVIEW,
        &format!(
            "narrative={}",
            narrative
                .replace('#', "%23")
                .replace('\n', "%0A")
                .replace(' ', "+")
        ),
        true,
    )
    .await;
    for heading in expected {
        assert!(
            answer.body.contains(heading),
            "{heading} in {}",
            answer.body
        );
    }
    assert!(!answer.body.contains(" id="), "{}", answer.body);
}

// spec: WIT-27
#[tokio::test]
async fn a_relative_link_of_a_narrative_leads_to_the_collected_doc_it_resolves_to() {
    // The page of the use case: docs/functional/billing/use-cases/pay-invoice/pay-by-card.md.
    let narrative = "See [guide](../../../../../guide.md#setup), [manual](../../../../manual.md), \
        [spaced](../../../../my%20guide.md), [gone](missing.md), [root](/guide.md), [above](../../../../../../guide.md), \
        [encoded](%2E%2E/%2e%2E/../../manual.md), [slashed](..%2F..%2F../../manual.md), \
        [here](#steps), <ada@example.org> and ![shot](shot.png).";
    let repo = generated_repo();
    let root = repo.path();
    let mut generated = use_case(narrative);
    generated.narrative = Some(format!("Generated. {narrative}"));
    retrodoc_core::artifacts::save_use_cases(root, &[generated]).unwrap();
    edit(
        root,
        &Section::use_case("pay-invoice", "pay-by-card"),
        Fields {
            narrative: Some(narrative.into()),
            ..Fields::default()
        },
    );
    let expected = "<p>See <a href=\"/docs/guide.md#setup\">guide</a>, \
        <a href=\"/docs/docs/manual.md\">manual</a>, <a href=\"/docs/docs/my%20guide.md\">spaced</a>, gone, root, above, <a href=\"/docs/docs/manual.md\">encoded</a>, slashed, \
        <a href=\"#steps\">here</a>, <a href=\"mailto:ada@example.org\">ada@example.org</a> and shot.</p>";

    let page = get(root, USE_CASE).await;
    let generated_start = page.find("<div class=\"narrative\">").expect(&page);
    let body_start = page.rfind("<div class=\"narrative\">").expect(&page);
    assert!(
        generated_start < body_start,
        "the generated text and the body: {page}"
    );
    let block = |start: usize| &page[start..start + page[start..].find("</div>").unwrap()];
    assert!(
        block(generated_start).contains(&expected.replace("<p>See", "<p>Generated. See")),
        "{}",
        block(generated_start)
    );
    assert!(
        block(body_start).contains(expected),
        "{}",
        block(body_start)
    );
    let preview = preview_block(form_block(&page)).expect(&page);
    assert!(preview.contains(expected), "{preview}");

    let sent = narrative
        .replace('%', "%25")
        .replace('#', "%23")
        .replace('&', "%26")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace(' ', "+");
    let answer = post(root, PREVIEW, &format!("narrative={sent}"), true).await;
    assert_eq!(answer.body, format!("{expected}\n"));
}
