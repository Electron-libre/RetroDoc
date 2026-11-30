//! `retrodoc feedback` (`specs/feedback-export.md`): the reviews of a tester written as anonymous
//! feedback they read, then attach to their report. No LLM call, nothing sent.

use std::path::{Path, PathBuf};

use anyhow::Context;
use retrodoc_docs::{edits, feedback, reviews, GeneratedDocs};

use super::docs::NO_DOCS;
use super::workspace::repo_root;

/// Writes the feedback of the repository at `path` to `output` (`.retrodoc/feedback.json` when
/// `None`), with the comments of the reviews when `with_comments`, then prints it.
pub fn run(path: &Path, output: Option<&Path>, with_comments: bool) -> anyhow::Result<()> {
    let repo_root = repo_root(path)?;
    let output = output.map_or_else(|| default_path(&repo_root), Path::to_path_buf);
    refuse_human_work(&repo_root, &output)?;
    // Read whole before anything is written: a feedback without the edits would say none was made.
    let edits = edits::load(&repo_root).context("the edits cannot be read")?;
    let reviews = reviews::load(&repo_root).context("the reviews cannot be read")?;
    let docs = GeneratedDocs::load_with_edits(&repo_root, &[], edits)?.context(NO_DOCS)?;
    let feedback = feedback::feedback(&docs, &reviews, with_comments);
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

/// Refuses an `output` that would replace the human reviews or edits, or a file of the cache
/// (FBK-18).
fn refuse_human_work(repo_root: &Path, output: &Path) -> anyhow::Result<()> {
    let target = resolved(output)?;
    let cache = repo_root.join(".retrodoc").join("cache");
    // The folder itself resolved: a `.retrodoc` that is a link resolves to its target.
    let cache = cache.canonicalize().unwrap_or(cache);
    let human = [
        reviews::reviews_path(repo_root),
        edits::edits_path(repo_root),
    ]
    .iter()
    .map(|path| resolved(path))
    .collect::<anyhow::Result<Vec<_>>>()?;
    if human.contains(&target) || target.starts_with(&cache) {
        anyhow::bail!(
            "refused: {} holds the human work or the cache of RetroDoc, write the feedback elsewhere",
            output.display()
        );
    }
    Ok(())
}

/// `path` made absolute, its folder resolved (symbolic links, `.` and `..`) when it exists.
fn resolved(path: &Path) -> anyhow::Result<PathBuf> {
    let absolute = std::path::absolute(path)
        .with_context(|| format!("could not resolve {}", path.display()))?;
    let (Some(parent), Some(name)) = (absolute.parent(), absolute.file_name()) else {
        return Ok(absolute);
    };
    Ok(parent
        .canonicalize()
        .unwrap_or_else(|_| parent.to_path_buf())
        .join(name))
}

fn default_path(repo_root: &Path) -> PathBuf {
    repo_root.join(".retrodoc").join("feedback.json")
}
