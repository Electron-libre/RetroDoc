//! `init --provider`: the `retrodoc.toml` it writes holds the recommended model of the provider the tester holds a
//! key for, and a `generate` that follows asks that model with no line edited but the endpoint, which the fake
//! server stands in for (`specs/pipeline-settings.md`).

mod support;

use std::path::Path;
use std::process::{Command, Output};

use support::{git, FakeLlm};

/// A repository of one source file and one commit, with no `retrodoc.toml`.
fn bare_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("app.rb"), "class Order; end\n").unwrap();
    git(dir.path(), &["init", "-q"]);
    git(dir.path(), &["add", "."]);
    git(dir.path(), &["commit", "-q", "-m", "Orders"]);
    dir
}

/// Runs `retrodoc` with `args` on `dir`, `keys` set and every provider key unset otherwise.
fn retrodoc_with(dir: &Path, args: &[&str], keys: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_retrodoc"));
    command
        .args(args)
        .arg("--path")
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

/// The `[llm]` table of the `retrodoc.toml` of `dir`.
fn llm_table(dir: &Path) -> toml::Table {
    let raw = std::fs::read_to_string(dir.join("retrodoc.toml")).unwrap();
    let table: toml::Table = toml::from_str(&raw).unwrap();
    table["llm"].as_table().unwrap().clone()
}

/// Points the `[llm]` of the `retrodoc.toml` of `dir` at `llm`, its only edit.
fn point_at(dir: &Path, llm: &FakeLlm) {
    let path = dir.join("retrodoc.toml");
    let raw = std::fs::read_to_string(&path).unwrap();
    let pointed = raw.replacen(
        "[llm]\n",
        &format!("[llm]\nbase_url = \"{}\"\n", llm.url),
        1,
    );
    assert_ne!(raw, pointed, "no [llm] section in {raw}");
    std::fs::write(path, pointed).unwrap();
}

/// `init --provider <provider>` (none: no option), then `generate` against a fake server with `key` set; the
/// model and the `reasoning_effort` of each request the server received.
fn models_asked_after_init(provider: Option<&str>, key: &str) -> Vec<(String, Option<String>)> {
    let dir = bare_repo();
    let mut args = vec!["init"];
    args.extend(provider.map(|p| ["--provider", p]).into_iter().flatten());
    let init = retrodoc_with(dir.path(), &args, &[]);
    assert!(init.status.success(), "{}", text(&init));
    assert!(text(&init).contains(key), "{}", text(&init));

    let llm = FakeLlm::start(|_| r#"{"domains":[]}"#.to_string());
    point_at(dir.path(), &llm);
    let run = retrodoc_with(
        dir.path(),
        &["generate", "--no-confidence"],
        &[(key, "unused")],
    );
    assert!(run.status.success(), "{}", text(&run));
    let models: Vec<(String, Option<String>)> = llm
        .calls()
        .into_iter()
        .map(|call| (call.model, call.reasoning_effort))
        .collect();
    assert!(!models.is_empty(), "no LLM call");
    models
}

// spec: SET-H1
#[test]
fn a_deepseek_key_runs_after_init_with_the_recommended_deepseek_model() {
    let models = models_asked_after_init(Some("deepseek"), "DEEPSEEK_API_KEY");

    assert!(
        models
            .iter()
            .all(|(m, effort)| m == "deepseek-flash" && effort.as_deref() == Some("none")),
        "{models:?}"
    );
}

// spec: SET-H2
#[test]
fn an_openrouter_key_runs_after_init_with_the_recommended_openrouter_model() {
    let models = models_asked_after_init(None, "OPENROUTER_API_KEY");

    assert!(
        models
            .iter()
            .all(|(m, effort)| m == "deepseek/deepseek-v4.1-flash" && effort.is_none()),
        "{models:?}"
    );
}

// spec: SET-10, SET-13
#[test]
fn init_writes_the_provider_its_model_its_effort_and_its_key_variable() {
    for (provider, model, effort, key) in [
        (
            "openrouter",
            "deepseek/deepseek-v4.1-flash",
            None,
            "OPENROUTER_API_KEY",
        ),
        (
            "deepseek",
            "deepseek-flash",
            Some("none"),
            "DEEPSEEK_API_KEY",
        ),
    ] {
        let dir = bare_repo();
        let output = retrodoc_with(dir.path(), &["init", "--provider", provider], &[]);
        assert!(output.status.success(), "{}", text(&output));

        let llm = llm_table(dir.path());
        assert_eq!(llm["provider"].as_str(), Some(provider));
        assert_eq!(llm["model"].as_str(), Some(model));
        assert_eq!(
            llm.get("reasoning_effort").and_then(toml::Value::as_str),
            effort
        );
        assert_eq!(llm["api_key_env"].as_str(), Some(key));
        assert!(text(&output).contains(key), "{}", text(&output));
    }
}

// spec: SET-11
#[test]
fn init_refuses_another_provider_and_writes_nothing() {
    let dir = bare_repo();

    let output = retrodoc_with(dir.path(), &["init", "--provider", "anthropic"], &[]);

    assert!(!output.status.success());
    let all = text(&output);
    assert!(
        all.contains("openrouter") && all.contains("deepseek"),
        "{all}"
    );
    assert!(!dir.path().join("retrodoc.toml").exists());
}
