//! The mistakes of a first run end on a message that says what to do (specs/first-run-errors.md).

mod support;

use std::process::{Command, Output};

use support::repo_with_config;

const FILES: &[(&str, &str)] = &[("app/orders.py", "def list_orders():\n    return []\n")];

/// Runs `generate` on `dir` with only the variables of `keys` set among the API keys.
fn generate_with_keys(dir: &std::path::Path, keys: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_retrodoc"));
    command
        .args(["generate", "--path"])
        .arg(dir)
        .current_dir(dir)
        .env_remove("OPENROUTER_API_KEY")
        .env_remove("DEEPSEEK_API_KEY")
        .env_remove("RUST_LOG");
    for (name, value) in keys {
        command.env(name, value);
    }
    command.output().unwrap()
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

// spec: FRE-H1, FRE-1
#[test]
fn a_missing_key_says_how_to_set_it() {
    let dir = repo_with_config(FILES, "[llm]\nprovider = \"openrouter\"\nmodel = \"m\"\n");

    let output = generate_with_keys(dir.path(), &[]);

    assert!(!output.status.success());
    let message = text(&output);
    for expected in [
        "OPENROUTER_API_KEY",
        "export OPENROUTER_API_KEY=",
        ".env",
        "api_key_env",
    ] {
        assert!(
            message.contains(expected),
            "{expected:?} missing from: {message}"
        );
    }
}

// spec: FRE-5
#[test]
fn a_missing_key_names_the_key_of_the_other_provider_when_it_is_set() {
    let dir = repo_with_config(
        FILES,
        "[llm]\nprovider = \"deepseek\"\napi_key_env = \"DEEPSEEK_API_KEY\"\nmodel = \"deepseek-chat\"\n",
    );

    let output = generate_with_keys(dir.path(), &[("OPENROUTER_API_KEY", "sk-or-v1-secret")]);

    assert!(!output.status.success());
    let message = text(&output);
    assert!(message.contains("DEEPSEEK_API_KEY"), "{message}");
    assert!(message.contains("OPENROUTER_API_KEY is set"), "{message}");
    assert!(message.contains(r#"provider = "openrouter""#), "{message}");
    assert!(
        !message.contains("sk-or-v1-secret"),
        "the key is printed: {message}"
    );
}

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

/// The LLM answers like the shop, except `pass`, refused with `status` while `refusing` is set.
fn refusing(
    pass: &'static str,
    status: &'static str,
    refusing: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> support::FakeLlm {
    let app = shop_app();
    support::FakeLlm::turns(move |call| {
        if call.pass == pass && refusing.load(std::sync::atomic::Ordering::SeqCst) {
            support::Turn::Error(status)
        } else {
            support::Turn::Text(app.answer(call))
        }
    })
}

// spec: FRE-2, FRE-10
#[test]
fn a_refused_key_stops_each_pass_that_would_go_on_without_an_answer() {
    for pass in ["sources", "business-files", "roles-unmatched", "reconcile"] {
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let llm = refusing(pass, "401 Unauthorized", flag);
        let dir = support::repo(SHOP, &llm);

        let output = support::generate(dir.path());

        let all = text(&output);
        assert!(!output.status.success(), "{pass}: the run went on:\n{all}");
        assert!(
            all.contains("refused the API key in RETRODOC_TEST_FAKE_LLM_KEY"),
            "{pass}:\n{all}"
        );
        assert_eq!(llm.calls_of(pass).len(), 1, "{pass}: asked again");
    }
}

// spec: FRE-H2, FRE-3, FRE-10
#[test]
fn a_run_out_of_credit_stops_then_resumes_once_credit_is_added() {
    let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let llm = refusing(
        "business-files",
        "402 Payment Required",
        std::sync::Arc::clone(&flag),
    );
    let dir = support::repo(SHOP, &llm);

    let output = support::generate(dir.path());
    let all = text(&output);
    assert!(!output.status.success(), "the run went on:\n{all}");
    assert!(all.contains("no credit left"), "{all}");
    assert!(all.contains("resumes where it stopped"), "{all}");
    let briefs = llm.calls_of("brief").len();

    flag.store(false, std::sync::atomic::Ordering::SeqCst);
    let output = support::generate(dir.path());

    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(
        llm.calls_of("brief").len(),
        briefs,
        "the brief was asked again"
    );
}
