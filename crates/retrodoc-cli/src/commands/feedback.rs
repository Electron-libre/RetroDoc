//! `retrodoc feedback` (`specs/feedback-export.md`): the reviews of a tester written as anonymous
//! feedback they read, then attach to their report. No LLM call, nothing sent.

use std::path::{Path, PathBuf};

use anyhow::Context;
use retrodoc_docs::{feedback, reviews, GeneratedDocs};

use super::docs::NO_DOCS;
use super::workspace::repo_root;

/// Writes the feedback of the repository at `path` to `output` (`.retrodoc/feedback.json` when
/// `None`), with the comments of the reviews when `with_comments`, then prints it.
pub fn run(path: &Path, output: Option<&Path>, with_comments: bool) -> anyhow::Result<()> {
    let repo_root = repo_root(path)?;
    let docs = GeneratedDocs::load(&repo_root, &[])?.context(NO_DOCS)?;
    let reviews = reviews::load(&repo_root).context("the reviews cannot be read")?;
    let feedback = feedback::feedback(&docs, &reviews, with_comments);
    let output = output.map_or_else(|| default_path(&repo_root), Path::to_path_buf);
    retrodoc_core::cache::save_json(&output, &feedback)
        .with_context(|| format!("could not write {}", output.display()))?;
    let written = std::fs::read_to_string(&output)
        .with_context(|| format!("could not read back {}", output.display()))?;
    println!("{written}");
    if with_comments {
        tracing::warn!(
            "the comments can name the application: read them before you share the file"
        );
    }
    println!(
        "Feedback written to {}: read it, then attach it to your report.",
        output.display()
    );
    Ok(())
}

fn default_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".retrodoc").join("feedback.json")
}
