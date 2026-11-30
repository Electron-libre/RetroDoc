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
        message.contains(r#"api_key_env = "OPENROUTER_API_KEY""#),
        "{message}"
    );
    assert!(
        message.contains(r#"model = "deepseek/deepseek-v4.1-flash""#),
        "{message}"
    );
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

/// Runs `args` with `--path dir`, which must fail; its output.
fn refused_on(dir: &std::path::Path, args: &[&str]) -> String {
    let output = support::run(dir, args);
    let all = text(&output);
    assert!(!output.status.success(), "{args:?} did not fail:\n{all}");
    all
}

// spec: FRE-4, FRE-11
#[test]
fn init_refuses_a_directory_that_is_not_a_git_repository() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("main.py"), "print('hi')\n").unwrap();

    let all = refused_on(dir.path(), &["init"]);

    assert!(all.contains("is not the root of a Git repository"), "{all}");
    assert!(
        all.contains(&dir.path().canonicalize().unwrap().display().to_string()),
        "{all}"
    );
    assert!(
        !dir.path().join("retrodoc.toml").exists(),
        "retrodoc.toml written"
    );
}

// spec: FRE-4
#[test]
fn scan_and_generate_refuse_a_directory_that_is_not_a_git_repository() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("main.py"), "print('hi')\n").unwrap();
    std::fs::write(dir.path().join("retrodoc.toml"), "[llm]\nmodel = \"m\"\n").unwrap();

    for command in ["scan", "generate"] {
        let all = refused_on(dir.path(), &[command]);

        assert!(
            all.contains("is not the root of a Git repository"),
            "{command}: {all}"
        );
        assert!(all.contains("history"), "{command}: {all}");
        assert!(
            !all.contains("class=Repository"),
            "{command}: libgit2's error: {all}"
        );
    }
}

// spec: FRE-8
#[test]
fn a_folder_inside_a_repository_names_its_root() {
    let repo = repo_with_config(FILES, "[llm]\nmodel = \"m\"\n");
    let root = repo.path().canonicalize().unwrap();

    for command in ["init", "scan"] {
        let all = refused_on(&repo.path().join("app"), &[command]);

        assert!(
            all.contains(&format!("--path {}", root.display())),
            "{command}: {all}"
        );
    }
}

// spec: FRE-4
#[test]
fn a_path_that_does_not_exist_is_said_not_found() {
    let dir = tempfile::tempdir().unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_retrodoc"))
        .args(["init", "--path"])
        .arg(dir.path().join("nowhere"))
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(
        text(&output).contains("path not found"),
        "{}",
        text(&output)
    );
}

// spec: FRE-1
#[test]
fn an_empty_key_is_a_missing_key() {
    let dir = repo_with_config(FILES, "[llm]\nprovider = \"openrouter\"\nmodel = \"m\"\n");

    let output = generate_with_keys(dir.path(), &[("OPENROUTER_API_KEY", "")]);

    assert!(!output.status.success());
    let message = text(&output);
    assert!(
        message.contains("OPENROUTER_API_KEY is not set"),
        "{message}"
    );
}

// spec: FRE-5
#[test]
fn a_missing_custom_key_never_suggests_the_provider_already_set() {
    let dir = repo_with_config(
        FILES,
        "[llm]\nprovider = \"openrouter\"\napi_key_env = \"RETRODOC_TEST_UNSET_KEY\"\nmodel = \"m\"\n",
    );

    let output = generate_with_keys(dir.path(), &[("OPENROUTER_API_KEY", "sk-or-v1-x")]);

    assert!(!output.status.success());
    let message = text(&output);
    assert!(message.contains("RETRODOC_TEST_UNSET_KEY"), "{message}");
    assert!(!message.contains(r#"provider = "openrouter""#), "{message}");
}

// spec: FRE-4, FRE-8
#[test]
fn the_git_directory_itself_is_refused_with_the_root_named() {
    let repo = repo_with_config(FILES, "[llm]\nmodel = \"m\"\n");
    let root = repo.path().canonicalize().unwrap();

    let all = refused_on(&repo.path().join(".git"), &["init"]);

    assert!(all.contains(&format!("--path {}", root.display())), "{all}");
    assert!(!repo.path().join(".git/retrodoc.toml").exists());
}
