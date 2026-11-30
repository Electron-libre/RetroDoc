//! `retrodoc feedback` writes the reviews of a tester as anonymous feedback
//! (`specs/feedback-export.md`).

mod support;

use std::path::Path;
use std::process::Output;

use support::{generate, run, warnings, App, FakeLlm};

/// A shop documented by `generate`: the domain `orders`, its feature `list-orders` and its use
/// case `list-orders`.
fn shop() -> (tempfile::TempDir, FakeLlm) {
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
    assert!(output.status.success(), "{}", text(&output));
    (dir, llm)
}

/// The tester's verdicts: the feature wrong, the use case validated, each with a comment.
fn write_reviews(dir: &Path) {
    let review = |kind: &str, id: &str, status: &str| {
        serde_json::json!({
            "kind": kind, "id": id, "status": status, "comment": "the shop sells orders",
            "author": "Tester Name", "reviewed_at": "2026-11-30T10:00:00Z", "fingerprint": "x",
        })
    };
    std::fs::write(
        dir.join(".retrodoc/reviews.json"),
        serde_json::json!({ "version": 1, "reviews": [
            review("feature", "list-orders", "wrong"),
            review("use_case", "list-orders/list-orders", "validated"),
        ] })
        .to_string(),
    )
    .unwrap();
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn feedback_file(dir: &Path) -> std::path::PathBuf {
    dir.join(".retrodoc/feedback.json")
}

// spec: FBK-H1, FBK-1, FBK-2, FBK-10, FBK-11
#[test]
fn the_feedback_is_written_printed_and_names_nothing_of_the_application() {
    let (dir, llm) = shop();
    write_reviews(dir.path());
    let calls = llm.calls().len();

    let output = run(dir.path(), &["feedback"]);

    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(llm.calls().len(), calls, "no LLM call");
    let written = std::fs::read_to_string(feedback_file(dir.path())).unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(&written), "{stdout}");
    assert!(stdout.contains(".retrodoc/feedback.json"), "{stdout}");
    let json: serde_json::Value = serde_json::from_str(&written).unwrap();
    assert_eq!(json["version"], 1);
    assert_eq!(json["retrodoc"], env!("CARGO_PKG_VERSION"));
    let statuses: Vec<_> = json["reviews"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["kind"].as_str().unwrap(), r["status"].as_str().unwrap()))
        .collect();
    assert_eq!(statuses, [("feature", "wrong"), ("use_case", "validated")]);
    assert_eq!(json["sections"][1]["wrong"], 1);
    assert_eq!(json["application"]["extensions"]["rb"], 2);
    assert_ne!(json["run"]["models"].as_array().unwrap().len(), 0);
    for named in [
        "order",
        "Order",
        "shop",
        "app/",
        "Tester Name",
        &dir.path().display().to_string(),
    ] {
        assert!(!written.contains(named), "{named} in {written}");
    }
}

// spec: FBK-H2, FBK-8, FBK-9
#[test]
fn the_comments_are_written_when_asked_with_a_warning() {
    let (dir, _llm) = shop();
    write_reviews(dir.path());

    let output = run(dir.path(), &["feedback", "--comments"]);

    assert!(output.status.success(), "{}", text(&output));
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(feedback_file(dir.path())).unwrap()).unwrap();
    for row in json["reviews"].as_array().unwrap() {
        assert_eq!(row["comment"], "the shop sells orders");
    }
    let warnings = warnings(&output);
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("the comments can name the application")),
        "{warnings:?}"
    );
}

// spec: FBK-11
#[test]
fn the_output_option_names_the_file() {
    let (dir, _llm) = shop();

    let output = run(dir.path(), &["feedback", "--output", "out/feedback.json"]);

    assert!(output.status.success(), "{}", text(&output));
    assert!(dir.path().join("out/feedback.json").is_file());
    assert!(!feedback_file(dir.path()).exists());
}

// spec: FBK-14
#[test]
fn a_repository_never_generated_fails_and_writes_nothing() {
    let llm = FakeLlm::start(|_| String::new());
    let dir = support::repo(&[("app/order.rb", "class Order\nend\n")], &llm);

    let output = run(dir.path(), &["feedback"]);

    assert!(!output.status.success());
    assert!(
        text(&output).contains("retrodoc generate"),
        "{}",
        text(&output)
    );
    assert!(!feedback_file(dir.path()).exists());
}

// spec: FBK-15
#[test]
fn unreadable_reviews_fail_and_write_nothing() {
    let (dir, _llm) = shop();
    std::fs::write(dir.path().join(".retrodoc/reviews.json"), "{ not json").unwrap();

    let output = run(dir.path(), &["feedback"]);

    assert!(!output.status.success());
    assert!(text(&output).contains("reviews.json"), "{}", text(&output));
    assert!(!feedback_file(dir.path()).exists());
}

// spec: FBK-17
#[test]
fn unreadable_edits_fail_and_write_nothing() {
    let (dir, _llm) = shop();
    std::fs::write(dir.path().join(".retrodoc/edits.json"), "{ not json").unwrap();

    let output = run(dir.path(), &["feedback"]);

    assert!(!output.status.success());
    assert!(text(&output).contains("edits.json"), "{}", text(&output));
    assert!(!feedback_file(dir.path()).exists());
}

// spec: FBK-18
#[test]
fn an_output_over_the_human_work_or_the_cache_is_refused() {
    let (dir, _llm) = shop();
    write_reviews(dir.path());
    let reviews = std::fs::read(dir.path().join(".retrodoc/reviews.json")).unwrap();

    for output in [
        ".retrodoc/reviews.json",
        "./.retrodoc/edits.json",
        ".retrodoc/cache/features.yaml",
    ] {
        let run = run(dir.path(), &["feedback", "--output", output]);
        assert!(!run.status.success(), "{output}");
        assert!(text(&run).contains("refused"), "{}", text(&run));
    }
    assert_eq!(
        std::fs::read(dir.path().join(".retrodoc/reviews.json")).unwrap(),
        reviews
    );
    assert!(!dir.path().join(".retrodoc/edits.json").exists());
}
