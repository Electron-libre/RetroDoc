//! The paths of `[ingest] existing_docs_paths` are read whatever the case of their last name, and a
//! path that matches nothing is reported by the commands that ingest.

mod support;

use std::path::Path;

use support::{repo_with_config, stdout_of};

const NO_SERVER: &str =
    "[llm]\nmodel = \"m\"\nbase_url = \"http://127.0.0.1:9/chat/completions\"\n";

/// A committed repo holding `files` and a `retrodoc.toml` with `ingest`, then no server.
fn repo(files: &[&str], ingest: &str) -> tempfile::TempDir {
    let files: Vec<(&str, &str)> = files.iter().map(|file| (*file, "# Title\n")).collect();
    repo_with_config(&files, &format!("{NO_SERVER}\n[ingest]\n{ingest}\n"))
}

/// The docs `scan` lists as taken as input.
fn docs_taken(stdout: &str) -> Vec<&str> {
    stdout
        .lines()
        .skip_while(|line| !line.starts_with("Existing Markdown docs taken as input"))
        .skip(1)
        .filter_map(|line| line.strip_prefix("  - "))
        .collect()
}

fn warnings(stdout: &str) -> Vec<&str> {
    stdout
        .lines()
        .filter(|line| line.contains("WARN"))
        .collect()
}

fn scan(dir: &Path) -> String {
    stdout_of(dir, "scan")
}

// spec: REC-18
#[test]
fn the_default_paths_read_a_lowercase_readme() {
    let dir = repo(&["readme.md", "docs/guide.md"], "");
    let stdout = scan(dir.path());
    assert_eq!(
        docs_taken(&stdout),
        ["docs/guide.md", "readme.md"],
        "{stdout}"
    );
    assert!(warnings(&stdout).is_empty(), "{stdout}");
}

// spec: REC-18
// A case-insensitive file system holds one of two names that differ by case only.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[test]
fn a_configured_folder_is_read_whatever_its_case() {
    let dir = repo(&["Docs/guide.md"], "existing_docs_paths = [\"docs\"]");
    let stdout = scan(dir.path());
    assert_eq!(docs_taken(&stdout), ["Docs/guide.md"], "{stdout}");
}

// spec: REC-19
#[test]
fn a_path_that_matches_nothing_is_warned_of_once() {
    let dir = repo(&["README.md", "src/main.rs"], "");
    let stdout = scan(dir.path());
    let warnings = warnings(&stdout);
    assert_eq!(warnings.len(), 1, "{stdout}");
    assert!(warnings[0].contains("`docs`"), "{stdout}");
    assert!(warnings[0].contains("no existing doc is read"), "{stdout}");
    assert_eq!(docs_taken(&stdout), ["README.md"], "{stdout}");
}

// spec: REC-20
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[test]
fn every_case_variant_is_read() {
    let dir = repo(
        &["README.md", "Readme.md"],
        "existing_docs_paths = [\"readme.md\"]",
    );
    let stdout = scan(dir.path());
    assert_eq!(docs_taken(&stdout), ["README.md", "Readme.md"], "{stdout}");
    assert!(warnings(&stdout).is_empty(), "{stdout}");
}

// spec: REC-20
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[test]
fn a_generated_docs_folder_leaves_the_project_docs_read() {
    let dir = repo(&["Docs/guide.md", "docs/functional/index.md"], "");
    let stdout = scan(dir.path());
    assert!(docs_taken(&stdout).contains(&"Docs/guide.md"), "{stdout}");
}
