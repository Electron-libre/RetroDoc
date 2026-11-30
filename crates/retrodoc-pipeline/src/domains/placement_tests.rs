//! The placement of the resources the clustering left out (`specs/left-out-resources.md`). Internal: the two
//! answers of the domains pass are scripted by the fake LLM of the pipeline, which the binary does not take.

use super::tests::shop_surface;
use super::*;

use crate::brief::ProductBrief;
use crate::corrections::Corrections;
use crate::testing::FakeLlm;

/// Ordering holds `order`, billing `invoice`; `webhook` is left out.
const CLUSTERING: &str = r#"{"domains":[
    {"slug":"ordering","name":"Ordering","description":"Placing orders","resources":["order"],"entities":["Order"]},
    {"slug":"billing","name":"Billing","description":"Invoicing","resources":["invoice"],"entities":["Invoice"]}]}"#;

const WEBHOOK_TO_BILLING: &str = r#"{"placements":[{"resource":"webhook","domain":"billing"}]}"#;

async fn build(dir: &std::path::Path, llm: &FakeLlm) -> DomainMap {
    build_domains_from_surface(
        dir,
        &shop_surface(),
        &ProductBrief::default(),
        llm,
        &Corrections::default(),
    )
    .await
    .unwrap()
}

fn domain<'a>(map: &'a DomainMap, slug: &str) -> Option<&'a DomainCluster> {
    map.domains.iter().find(|d| d.slug == slug)
}

// spec: LOR-H1, LOR-1, LOR-4 (internal: the answers of both calls are scripted by the pipeline's fake LLM)
#[tokio::test]
async fn a_left_out_resource_the_placement_places_joins_that_domain_with_its_files() {
    let dir = tempfile::tempdir().unwrap();
    let llm = FakeLlm::sequence(&[CLUSTERING, WEBHOOK_TO_BILLING]);

    let map = build(dir.path(), &llm).await;

    let billing = domain(&map, "billing").unwrap();
    assert_eq!(billing.resources, ["invoice", "webhook"]);
    assert!(billing.paths.iter().any(|p| p.ends_with("hooks.rb")));
    // Only the left-out entity `Customer` stays in the bucket.
    assert_eq!(
        domain(&map, UNCATEGORIZED_SLUG).unwrap().resources,
        Vec::<String>::new()
    );
    let saved = DomainMap::load(dir.path()).unwrap();
    assert_eq!(
        domain(&saved, "billing").unwrap().resources,
        ["invoice", "webhook"]
    );

    assert_eq!(llm.calls(), 2);
    let prompt = &llm.prompts()[1];
    assert!(prompt.contains("\"webhook\""), "{prompt}");
    assert!(
        prompt.contains("\"billing\"") && prompt.contains("Invoicing"),
        "{prompt}"
    );
    assert!(
        prompt.contains("\"invoice\""),
        "the resources of a domain are shown: {prompt}"
    );
    assert!(
        !prompt.contains("\"order\" ("),
        "only the left-out resources are listed to place: {prompt}"
    );
    assert!(!prompt.contains(UNCATEGORIZED_SLUG), "{prompt}");
}

// spec: LOR-2 (internal: the answers of both calls are scripted by the pipeline's fake LLM)
#[tokio::test]
async fn a_left_out_resource_the_placement_leaves_out_stays_in_the_bucket() {
    let dir = tempfile::tempdir().unwrap();
    let llm = FakeLlm::sequence(&[
        r#"{"domains":[{"slug":"ordering","name":"Ordering","description":"d","resources":["order"],"entities":[]}]}"#,
        r#"{"placements":[{"resource":"invoice","domain":"ordering"}]}"#,
    ]);

    let map = build(dir.path(), &llm).await;

    assert_eq!(
        domain(&map, "ordering").unwrap().resources,
        ["order", "invoice"]
    );
    assert_eq!(
        domain(&map, UNCATEGORIZED_SLUG).unwrap().resources,
        ["webhook"]
    );
}

// spec: LOR-H2, LOR-3 (internal: the answer of the call is scripted by the pipeline's fake LLM)
#[tokio::test]
async fn no_placement_call_when_nothing_is_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let llm = FakeLlm::answering(
        r#"{"domains":[{"slug":"ordering","name":"Ordering","description":"d","resources":["order","invoice","webhook"],"entities":[]}]}"#,
    );

    let map = build(dir.path(), &llm).await;

    assert_eq!(llm.calls(), 1);
    assert_eq!(
        domain(&map, UNCATEGORIZED_SLUG).unwrap().resources,
        Vec::<String>::new()
    );
}

// spec: LOR-5 (internal: the answers of both calls are scripted by the pipeline's fake LLM)
#[tokio::test]
async fn a_placement_into_an_unnamed_domain_or_of_a_placed_resource_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let llm = FakeLlm::sequence(&[
        CLUSTERING,
        r#"{"placements":[{"resource":"webhook","domain":"shipping"},
            {"resource":"webhook","domain":"uncategorized"},
            {"resource":"order","domain":"billing"},
            {"resource":"ghost","domain":"billing"}]}"#,
    ]);

    let map = build(dir.path(), &llm).await;

    assert_eq!(domain(&map, "ordering").unwrap().resources, ["order"]);
    assert_eq!(domain(&map, "billing").unwrap().resources, ["invoice"]);
    assert_eq!(
        domain(&map, UNCATEGORIZED_SLUG).unwrap().resources,
        ["webhook"]
    );
}

// spec: LOR-6 (internal: the answers of both calls are scripted by the pipeline's fake LLM)
#[tokio::test]
async fn an_unreadable_placement_leaves_the_bucket_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let llm = FakeLlm::sequence(&[CLUSTERING, "not json"]);

    let map = build(dir.path(), &llm).await;

    assert_eq!(
        domain(&map, UNCATEGORIZED_SLUG).unwrap().resources,
        ["webhook"]
    );
    assert!(DomainMap::load(dir.path()).is_some());
}

// spec: LOR-7 (internal: the answer of the call is scripted by the pipeline's fake LLM)
#[tokio::test]
async fn no_placement_call_when_the_clustering_names_no_domain() {
    let dir = tempfile::tempdir().unwrap();
    let llm = FakeLlm::answering(r#"{"domains":[]}"#);

    let map = build(dir.path(), &llm).await;

    // An answer with no domain is asked once more, as any unusable answer: no third call.
    assert!(llm.calls() <= 2, "{}", llm.calls());
    let prompts = llm.prompts();
    assert!(
        prompts.iter().all(|p| !p.contains("Resources left out")),
        "{prompts:?}"
    );
    assert_eq!(
        domain(&map, UNCATEGORIZED_SLUG).unwrap().resources,
        ["invoice", "order", "webhook"]
    );
}

// spec: LOR-8 (internal: the answers of both calls are scripted by the pipeline's fake LLM)
#[tokio::test]
async fn a_rerun_reuses_the_placements_and_asks_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let llm = FakeLlm::sequence(&[CLUSTERING, WEBHOOK_TO_BILLING]);
    build(dir.path(), &llm).await;

    let again = build(dir.path(), &llm).await;

    assert_eq!(llm.calls(), 2);
    assert_eq!(
        domain(&again, "billing").unwrap().resources,
        ["invoice", "webhook"]
    );
}

// spec: LOR-9 (internal: the request of the placement is a constant of the binary, a test can't change it)
#[test]
fn the_domains_print_holds_the_placement_request() {
    let parts = from_surface::request_parts();
    assert!(parts.contains(&placement::REQUEST.part()), "{parts:?}");
}
