//! A cap in tokens stops a command before it passes it (specs/token-cap.md).

mod support;

use std::process::Output;

use support::{FakeLlm, Turn};

/// The tokens each call of the fake server reports: enough for the calls before the first one of
/// `business-files` to pass the low bound of the estimate (about 10,000 tokens), so that a cap set
/// there stops the run during it, not before it.
const PER_CALL: u64 = 5_000;

/// A shop the scripted LLM documents, with a README for the reconciliation to read.
fn shop_app() -> support::App {
    support::App {
        stack: "Ruby",
        source_extensions: vec!["rb"],
        chunk_boundaries: Vec::new(),
        business: "app/",
        entry: "app/orders_controller.rb",
        model: "app/order.rb",
    }
}

const SHOP: &[(&str, &str)] = &[
    (
        "app/orders_controller.rb",
        "get '/orders' do\n  Order.all\nend\n",
    ),
    ("app/order.rb", "class Order\nend\n"),
    (
        "README.md",
        "# Shop\n\n## Orders\n\nCustomers list their orders.\n",
    ),
    ("lib/tasks/cleanup.rake", "task :cleanup do\nend\n"),
];

/// The fake server answering like the shop, each call reporting [`PER_CALL`] tokens.
fn shop_llm() -> FakeLlm {
    let app = shop_app();
    FakeLlm::turns(move |call| Turn::Text(app.answer(call))).reporting(PER_CALL)
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// Runs `generate` with `extra` arguments on `dir`.
fn generate(dir: &std::path::Path, extra: &[&str]) -> Output {
    let mut args = vec!["generate"];
    args.extend_from_slice(extra);
    support::run(dir, &args)
}

/// The passes of an uncapped `generate` of the shop, one per call, in the order of the calls.
fn passes_of_a_full_run() -> Vec<String> {
    let llm = shop_llm();
    let dir = support::repo(SHOP, &llm);
    let output = generate(dir.path(), &[]);
    assert!(output.status.success(), "{}", text(&output));
    llm.calls().into_iter().map(|call| call.pass).collect()
}

/// The cap that lets the calls before the first one of `pass` go out, and not that one.
fn cap_before(passes: &[String], pass: &str) -> String {
    let index = passes
        .iter()
        .position(|p| p == pass)
        .unwrap_or_else(|| panic!("no call of {pass} in {passes:?}"));
    assert!(
        index > 0,
        "{pass} makes the first call, which always goes out"
    );
    (index as u64 * PER_CALL).to_string()
}

// spec: CAP-H1, CAP-1, CAP-2, CAP-3, CAP-4, CAP-11
#[test]
fn a_run_stopped_by_the_cap_names_what_is_left_and_resumes_from_there() {
    let passes = passes_of_a_full_run();
    let cap = cap_before(&passes, "use-cases");
    let llm = shop_llm();
    let dir = support::repo(SHOP, &llm);

    let output = generate(dir.path(), &["--token-cap", &cap]);

    let all = text(&output);
    assert!(!output.status.success(), "the run went on:\n{all}");
    assert!(all.contains("token cap stopped"), "{all}");
    assert!(all.contains(&format!("{cap} tokens used")), "{all}");
    assert!(
        all.contains("stopped `generate` in the pass `use-cases`"),
        "{all}"
    );
    assert!(all.contains("not reached: rules"), "{all}");
    assert!(all.contains("resumes where it stopped"), "{all}");
    assert!(
        llm.calls_of("use-cases").is_empty(),
        "the refused call was sent"
    );
    let briefs = llm.calls_of("brief").len();

    // The tokens of the stopped run are not counted again: the same cap lets the next run go on.
    let before = llm.calls().len();
    let output = generate(dir.path(), &["--token-cap", &cap]);
    assert!(llm.calls().len() > before, "{}", text(&output));

    let output = generate(dir.path(), &["--token-cap", "1000000"]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(
        llm.calls_of("brief").len(),
        briefs,
        "the brief was asked again"
    );
    assert!(!llm.calls_of("use-cases").is_empty());
}

// spec: CAP-7
#[test]
fn the_cap_stops_each_pass_that_would_go_on_without_an_answer() {
    let passes = passes_of_a_full_run();
    for pass in ["business-files", "roles-unmatched", "reconcile"] {
        let cap = cap_before(&passes, pass);
        let llm = shop_llm();
        let dir = support::repo(SHOP, &llm);

        let output = generate(dir.path(), &["--token-cap", &cap]);

        let all = text(&output);
        assert!(!output.status.success(), "{pass}: the run went on:\n{all}");
        assert!(all.contains("token cap"), "{pass}:\n{all}");
        assert!(
            llm.calls_of(pass).is_empty(),
            "{pass}: the refused call was sent"
        );
    }
}

// spec: CAP-5, CAP-1
#[test]
fn a_cap_under_the_low_bound_of_the_estimate_stops_before_any_call() {
    let llm = shop_llm();
    let dir = support::repo(SHOP, &llm);
    let config = std::fs::read_to_string(dir.path().join("retrodoc.toml")).unwrap();
    std::fs::write(
        dir.path().join("retrodoc.toml"),
        config.replace("[llm]\n", "[llm]\ntoken_cap = 1\n"),
    )
    .unwrap();

    let output = generate(dir.path(), &[]);

    let all = text(&output);
    assert!(!output.status.success(), "the run went on:\n{all}");
    assert!(all.contains("low bound"), "{all}");
    assert!(all.contains("cap of 1 "), "{all}");
    assert!(llm.calls().is_empty(), "a call was made");

    // The flag wins over the key.
    let output = generate(dir.path(), &["--token-cap", "1000000"]);
    assert!(output.status.success(), "{}", text(&output));
}

// spec: CAP-10
#[test]
fn a_cap_that_is_not_a_positive_integer_is_refused_before_any_call() {
    let llm = shop_llm();
    let dir = support::repo(SHOP, &llm);

    for command in ["generate", "ask"] {
        let mut args = vec![command];
        if command == "ask" {
            args.push("What can a customer do?");
        }
        args.extend(["--token-cap", "0"]);
        let all = text(&support::run(dir.path(), &args));
        assert!(all.contains("--token-cap"), "{command}: {all}");
    }

    let config = std::fs::read_to_string(dir.path().join("retrodoc.toml")).unwrap();
    for value in ["0", "-5", "1.5", "\"many\""] {
        std::fs::write(
            dir.path().join("retrodoc.toml"),
            config.replace("[llm]\n", &format!("[llm]\ntoken_cap = {value}\n")),
        )
        .unwrap();
        let output = generate(dir.path(), &[]);
        let all = text(&output);
        assert!(!output.status.success(), "{value}: the run went on:\n{all}");
        assert!(all.contains("token_cap"), "{value}: {all}");
    }
    assert!(llm.calls().is_empty(), "a call was made");
}

// spec: CAP-5
#[test]
fn a_forced_run_the_cap_refuses_keeps_the_saved_results() {
    let llm = shop_llm();
    let dir = support::repo(SHOP, &llm);
    let output = generate(dir.path(), &[]);
    assert!(output.status.success(), "{}", text(&output));
    let features = dir.path().join(".retrodoc/cache/features.yaml");
    assert!(features.is_file());

    let output = generate(dir.path(), &["--force", "--token-cap", "1"]);

    let all = text(&output);
    assert!(!output.status.success(), "the run went on:\n{all}");
    assert!(all.contains("low bound"), "{all}");
    assert!(
        features.is_file(),
        "--force removed the saved results of a refused run"
    );
}
