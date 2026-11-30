//! Raw loading of existing Markdown documents listed by
//! `ingest.existing_docs_paths` in `retrodoc.toml`. Structural parsing
//! (sections, front-matter) is left to the passes that read them; here we
//! just locate the files and their content. A configured path with no exact
//! hit reads the entry of its folder whose name differs only by case
//! (`specs/docs-reconciliation.md` REC-18, REC-20).

use std::path::{Path, PathBuf};

use crate::error::IngestError;

#[derive(Debug, Clone)]
pub struct ExistingDoc {
    /// Path relative to the repo root.
    pub path: PathBuf,
    pub content: String,
}

/// What a configured path of `existing_docs_paths` points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// The entry of that name, or the only one whose name differs by case.
    Found(PathBuf),
    /// No exact entry and several that differ by case: the first in byte
    /// order is read.
    Picked(PathBuf),
    /// No entry of that name, in any case.
    Missing,
}

/// Finds the entry `configured` names under `repo_root`: the exact name, else
/// the entries of its folder whose name is equal ignoring case.
#[must_use]
pub fn resolve(repo_root: &Path, configured: &str) -> Resolution {
    let abs = repo_root.join(configured);
    if abs.exists() {
        return Resolution::Found(abs);
    }
    let (Some(parent), Some(name)) = (abs.parent(), abs.file_name().and_then(|n| n.to_str()))
    else {
        return Resolution::Missing;
    };
    let Ok(entries) = std::fs::read_dir(parent) else {
        return Resolution::Missing;
    };
    let name = name.to_lowercase();
    let mut matches: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|other| other.to_lowercase() == name)
        })
        .map(|entry| entry.path())
        .collect();
    matches.sort();
    match matches.len() {
        0 => Resolution::Missing,
        1 => Resolution::Found(matches.remove(0)),
        _ => Resolution::Picked(matches.remove(0)),
    }
}

/// The warnings of the configured paths that match nothing or were picked
/// among several case variants (REC-19, REC-20), one per path.
#[must_use]
pub fn path_warnings(repo_root: &Path, existing_docs_paths: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    existing_docs_paths
        .iter()
        .filter(|configured| seen.insert(configured.as_str()))
        .filter_map(|configured| match resolve(repo_root, configured) {
            Resolution::Found(_) => None,
            Resolution::Missing => Some(format!(
                "existing_docs_paths: `{configured}` matches no file or folder, the reconciliation reads nothing from it"
            )),
            Resolution::Picked(path) => Some(format!(
                "existing_docs_paths: `{configured}` matches several names that differ by case, `{}` is read",
                relative(repo_root, &path).display()
            )),
        })
        .collect()
}

/// Resolves `existing_docs_paths` (files or folders, relative to the repo
/// root, matched by case as [`resolve`] says) into a list of loaded Markdown
/// documents. A path that matches nothing is skipped: [`path_warnings`] names it.
///
/// # Errors
///
/// Returns an error if a configured file or folder exists but is unreadable
/// (permissions, invalid encoding).
pub fn load_existing_docs(
    repo_root: &Path,
    existing_docs_paths: &[String],
) -> Result<Vec<ExistingDoc>, IngestError> {
    let mut docs = Vec::new();
    for configured in existing_docs_paths {
        let abs = match resolve(repo_root, configured) {
            Resolution::Found(path) | Resolution::Picked(path) => path,
            Resolution::Missing => continue,
        };
        if abs.is_dir() {
            collect_markdown_in_dir(repo_root, &abs, &mut docs)?;
        } else if is_markdown(&abs) {
            push_doc(repo_root, &abs, &mut docs)?;
        }
    }
    docs.sort_by(|a, b| a.path.cmp(&b.path));
    docs.dedup_by(|a, b| a.path == b.path);
    Ok(docs)
}

fn is_markdown(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("md" | "mdx")
    )
}

fn push_doc(
    repo_root: &Path,
    abs_path: &Path,
    docs: &mut Vec<ExistingDoc>,
) -> Result<(), IngestError> {
    let content = std::fs::read_to_string(abs_path).map_err(|source| IngestError::Read {
        path: abs_path.to_path_buf(),
        source,
    })?;
    docs.push(ExistingDoc {
        path: relative(repo_root, abs_path).to_path_buf(),
        content,
    });
    Ok(())
}

fn relative<'a>(repo_root: &Path, path: &'a Path) -> &'a Path {
    path.strip_prefix(repo_root).unwrap_or(path)
}

fn collect_markdown_in_dir(
    repo_root: &Path,
    dir: &Path,
    docs: &mut Vec<ExistingDoc>,
) -> Result<(), IngestError> {
    for entry in std::fs::read_dir(dir).map_err(|source| IngestError::Read {
        path: dir.to_path_buf(),
        source,
    })? {
        let entry = entry.map_err(|source| IngestError::Read {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.is_dir() {
            // Skip RetroDoc's own output folder if it's reused as input.
            if path.file_name().and_then(|n| n.to_str()) == Some("_retrodoc") {
                continue;
            }
            collect_markdown_in_dir(repo_root, &path, docs)?;
        } else if is_markdown(&path) {
            push_doc(repo_root, &path, docs)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn loads_files_and_directories() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("README.md"), "# root").unwrap();
        fs::create_dir_all(root.join("docs/sub")).unwrap();
        fs::write(root.join("docs/a.md"), "# a").unwrap();
        fs::write(root.join("docs/sub/b.md"), "# b").unwrap();
        fs::write(root.join("docs/ignore.txt"), "not markdown").unwrap();

        let docs =
            load_existing_docs(root, &["README.md".to_string(), "docs".to_string()]).unwrap();
        let paths: Vec<_> = docs
            .iter()
            .map(|d| d.path.to_string_lossy().to_string())
            .collect();

        assert!(paths.contains(&"README.md".to_string()));
        assert!(paths.contains(&"docs/a.md".to_string()));
        assert!(paths.contains(&"docs/sub/b.md".to_string()));
        assert!(!paths.iter().any(|p| p.ends_with("ignore.txt")));
    }

    #[test]
    fn missing_configured_path_is_skipped_and_warned_of() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let paths = ["does-not-exist.md".to_string()];
        assert!(load_existing_docs(root, &paths).unwrap().is_empty());
        assert_eq!(path_warnings(root, &paths).len(), 1);
    }

    #[test]
    fn a_path_in_a_missing_folder_matches_nothing() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(resolve(dir.path(), "nope/README.md"), Resolution::Missing);
    }
}
