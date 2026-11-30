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
