//! `retrodoc-ingest`: basic ingestion of the analyzed repo (docs/ARCHITECTURE.md §4 step 1).
//!
//! Combines the file walk (respecting `.gitignore`), the per-file Git
//! history, and the loading of existing Markdown docs. The result is what
//! the pipeline passes start from.

pub mod doc_corpus;
pub mod error;
pub mod existing_docs;
pub mod git_history;
pub mod resolve;
pub mod signals;
pub mod structure;
pub mod walker;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub use error::IngestError;
pub use existing_docs::ExistingDoc;
pub use git_history::{CommitSubject, FileHistory};
pub use signals::{Signal, SignalKind};
pub use walker::{promote_to_source, FileEntry, FileKind, Promotion};

use retrodoc_core::config::IngestConfig;

#[derive(Debug, Clone)]
pub struct IngestResult {
    pub files: Vec<FileEntry>,
    pub history_by_path: HashMap<PathBuf, FileHistory>,
    pub existing_docs: Vec<ExistingDoc>,
    /// Subjects of the non-merge commits, newest first (read by the same walk
    /// as `history_by_path`).
    pub commits: Vec<CommitSubject>,
}

impl IngestResult {
    #[must_use]
    pub fn history_for(&self, path: &Path) -> Option<&FileHistory> {
        self.history_by_path.get(path)
    }
}

/// Checks that `dir` is the root of a Git repository, the one place where `RetroDoc` reads the
/// history and writes its files.
///
/// # Errors
///
/// [`IngestError::NotARepository`], naming the root of the repository `dir` is inside, if any.
/// A repository libgit2 refuses to open for another reason (owned by another user, corrupt) is
/// that error, not "not a repository".
pub fn check_repository(dir: &Path) -> Result<(), IngestError> {
    let same = |a: &Path| a.canonicalize().ok() == dir.canonicalize().ok();
    // `open` also takes a `.git` directory or a bare repository: the root is the working tree.
    let opened = match git2::Repository::open(dir) {
        Ok(repo) => Some(repo),
        Err(error) if error.code() == git2::ErrorCode::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    if opened
        .as_ref()
        .and_then(git2::Repository::workdir)
        .is_some_and(same)
    {
        return Ok(());
    }
    let root = opened
        .or_else(|| git2::Repository::discover(dir).ok())
        .and_then(|repo| repo.workdir().map(Path::to_path_buf))
        .map(|root| root.canonicalize().unwrap_or(root));
    Err(IngestError::NotARepository {
        dir: dir.to_path_buf(),
        root,
    })
}

/// Runs the full ingestion (files + git history + existing docs) on the
/// repo located at `repo_root`.
///
/// # Errors
///
/// Returns an error if walking the repo, reading the git history, or
/// loading existing Markdown docs fails.
pub fn run(repo_root: &Path, config: &IngestConfig) -> Result<IngestResult, IngestError> {
    let files = walker::walk_repo(repo_root, &config.extra_ignore)?;
    let git_history::HistoryScan {
        files: history_by_path,
        commits,
    } = git_history::scan_history(repo_root)?;
    let existing_docs = existing_docs::load_existing_docs(repo_root, &config.existing_docs_paths)?;

    Ok(IngestResult {
        files,
        history_by_path,
        existing_docs,
        commits,
    })
}
