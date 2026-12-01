//! A domain no feature belongs to is left out of the docs and listed in the debt report
//! (`specs/featureless-domains.md`).

mod support;

use std::path::Path;

use support::{generate, stdout_of, App, FakeLlm};

/// A shop documented by `generate` (the domain `orders` and its feature `list-orders`), to which
/// the domains `feeds` (named for an entity alone) and `operations` (whose one feature was set
/// aside as technical) are added, as the domains pass can name them.
fn shop_with_featureless_domains() -> (tempfile::TempDir, FakeLlm) {
    let app = App {
        stack: "Ruby",
        source_extensions: vec!["rb"],
        chunk_boundaries: Vec::new(),
        business: "app/",
        entry: "app/orders_controller.rb",
        model: "app/order.rb",
    };
    let llm = FakeLlm::start(move |call| app.answer(call));
    let dir = support::repo(
        &[
            (
                "app/orders_controller.rb",
                "get '/orders' do\n  Order.all\nend\n",
            ),
            ("app/order.rb", "class Order\nend\n"),
        ],
        &llm,
    );
    let output = generate(dir.path());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    append(
        dir.path(),
        "domains.yaml",
        "- slug: feeds\n  name: Feeds\n  description: Following the orders in a feed reader.\n  \
         entities:\n  - FeedToken\n\
         - slug: operations\n  name: Operations\n  description: Keeping the shop running.\n",
    );
    std::fs::write(
        dir.path().join(".retrodoc/cache/features-set-aside.yaml"),
        "- slug: database-backup\n  domain_slug: operations\n  name: Database backup\n  \
         description: Backs the database up.\n  entry_points:\n  - app/orders_controller.rb#backup\n  \
         technical: true\n",
    )
    .unwrap();
    (dir, llm)
}

fn append(dir: &Path, artifact: &str, items: &str) {
    let path = dir.join(".retrodoc/cache").join(artifact);
    let raw = std::fs::read_to_string(&path).unwrap();
    assert!(raw.starts_with("domains:\n"), "{raw}");
    std::fs::write(&path, format!("{}\n{items}", raw.trim_end())).unwrap();
}

fn render(dir: &Path) {
    let output = support::retrodoc(dir, "render");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

// spec: EDM-1, EDM-2
#[test]
fn a_domain_with_no_feature_gets_no_page_and_no_index_entry() {
    let (dir, _llm) = shop_with_featureless_domains();

    render(dir.path());

    let functional = dir.path().join("docs/functional");
    assert!(functional.join("orders/README.md").exists());
    assert!(!functional.join("feeds").exists());
    assert!(!functional.join("operations").exists());
    let index = std::fs::read_to_string(functional.join("llms.txt")).unwrap();
    assert!(index.contains("orders"), "{index}");
    assert!(
        !index.contains("feeds") && !index.contains("Feeds"),
        "{index}"
    );
    assert!(!index.contains("Operations"), "{index}");
}

// spec: EDM-5, EDM-6
#[test]
fn the_debt_report_lists_the_domains_with_no_feature_out_of_its_domain_table() {
    let (dir, _llm) = shop_with_featureless_domains();

    let report = stdout_of(dir.path(), "report");

    assert!(report.contains("## Domains with no feature"), "{report}");
    assert!(report.contains("| Feeds | 0 |"), "{report}");
    assert!(report.contains("| Operations | 1 |"), "{report}");
    let table = report
        .split("## Domains\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .unwrap_or_else(|| panic!("no domain table in {report}"));
    assert!(table.contains("| orders |"), "{table}");
    let lower = table.to_lowercase();
    assert!(!lower.contains("feeds"), "{table}");
    assert!(!lower.contains("operations"), "{table}");
}

// spec: EDM-9
#[test]
fn reading_a_run_whose_domains_are_missing_warns_of_the_features_left_out() {
    let (dir, _llm) = shop_with_featureless_domains();
    std::fs::remove_file(dir.path().join(".retrodoc/cache/domains.yaml")).unwrap();

    let report = stdout_of(dir.path(), "report");

    let warnings: Vec<&str> = report
        .lines()
        .filter(|line| line.contains("belong to no published domain"))
        .collect();
    assert_eq!(warnings.len(), 1, "{report}");
    assert!(warnings[0].contains("WARN"), "{report}");
    assert!(warnings[0].contains("1 feature(s)"), "{report}");
    assert!(
        warnings[0].contains("`retrodoc generate` writes their domain"),
        "{report}"
    );
    assert!(!report.contains("| orders |"), "{report}");
}

/// What names the feature `read-entry` of the "uncategorized" bucket, its rule and its entry point.
const BUCKET_TEXTS: [&str; 5] = [
    "read-entry",
    "Read an entry",
    "An entry read once stays read",
    "Entry cleanup",
    "app/entry.rb#read",
];

/// `shop_with_featureless_domains` with the bucket feature `read-entry`, set aside by the rules
/// pass with its rule dropped as noise (put back by `keep_rules`), an entry point its use cases
/// leave out and a technical feature set aside in the bucket; `list-orders` is set aside and
/// left uncovered alike.
fn shop_with_a_bucket_feature_set_aside() -> (tempfile::TempDir, FakeLlm) {
    use retrodoc_core::artifacts::{
        coverage::FeatureCoverage, AsideFeature, AsideRule, BehaviourCoverage, SetAside,
    };
    let (dir, llm) = shop_with_featureless_domains();
    let root = dir.path();
    append(
        root,
        "domains.yaml",
        "- slug: uncategorized\n  name: Uncategorized\n  description: What no domain claimed.\n  paths:\n  - app/entry.rb\n",
    );
    let mut features = retrodoc_core::artifacts::load_features(root).unwrap();
    let mut bucket = features[0].clone();
    bucket.slug = "read-entry".into();
    bucket.domain_slug = "uncategorized".into();
    bucket.name = BUCKET_TEXTS[1].into();
    features.push(bucket);
    retrodoc_core::artifacts::save_features(root, &features).unwrap();
    let aside_feature = |slug: &str, name: &str| AsideFeature {
        slug: slug.into(),
        name: name.into(),
        description: "Checks the fixtures.".into(),
        reason: "about tests".into(),
    };
    let aside_rule = |slug: &str, feature: &str, statement: &str| AsideRule {
        slug: slug.into(),
        feature: feature.into(),
        statement: statement.into(),
        class: "storage".into(),
        rule: None,
    };
    SetAside {
        features: vec![
            aside_feature("read-entry", BUCKET_TEXTS[1]),
            aside_feature("list-orders", "List orders"),
        ],
        rules: vec![
            aside_rule("read-entry-1", "read-entry", BUCKET_TEXTS[2]),
            aside_rule("list-orders-9", "list-orders", "An order row is stored"),
        ],
    }
    .save(root)
    .unwrap();
    BehaviourCoverage {
        by_feature: [
            ("read-entry", BUCKET_TEXTS[4]),
            ("list-orders", "app/orders_controller.rb#export"),
        ]
        .into_iter()
        .map(|(slug, id)| {
            (
                slug.to_string(),
                FeatureCoverage {
                    entry_points: 2,
                    uncovered: vec![id.to_string()],
                },
            )
        })
        .collect(),
        ..BehaviourCoverage::default()
    }
    .save(root)
    .unwrap();
    let set_aside = root.join(".retrodoc/cache/features-set-aside.yaml");
    let raw = std::fs::read_to_string(&set_aside).unwrap();
    std::fs::write(
        &set_aside,
        format!(
            "{raw}- slug: entry-cleanup\n  domain_slug: uncategorized\n  name: {}\n  \
             description: Purges old entries.\n  entry_points: []\n  technical: true\n",
            BUCKET_TEXTS[3]
        ),
    )
    .unwrap();
    let config = root.join("retrodoc.toml");
    let raw = std::fs::read_to_string(&config).unwrap();
    assert!(!raw.contains("[rules]"), "{raw}");
    std::fs::write(
        &config,
        format!("{raw}\n[rules]\nkeep_rules = [\"read-entry-1\"]\n"),
    )
    .unwrap();
    (dir, llm)
}

// spec: EDM-H1, EDM-8
#[test]
fn the_debt_report_names_no_feature_the_docs_leave_out() {
    let (dir, _llm) = shop_with_a_bucket_feature_set_aside();

    let report = stdout_of(dir.path(), "report");

    for text in BUCKET_TEXTS {
        assert!(
            !report.contains(text),
            "the report names `{text}`: {report}"
        );
    }
    assert!(report.contains("1 feature(s) without rules"), "{report}");
    assert!(report.contains("`list-orders` List orders"), "{report}");
    assert!(report.contains("1 rule(s) dropped as noise"), "{report}");
    assert!(report.contains("`list-orders-9`"), "{report}");
    assert!(report.contains("| list-orders | 2 | 1 |"), "{report}");
    assert!(
        report.contains("app/orders_controller.rb#export"),
        "{report}"
    );
    assert!(
        report.contains("| operations | Database backup | 1 |"),
        "{report}"
    );
}
