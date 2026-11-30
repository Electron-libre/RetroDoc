//! Raw loading of existing Markdown documents listed by
//! `ingest.existing_docs_paths` in `retrodoc.toml`. Structural parsing
//! (sections, front-matter) is left to the passes that read them; here we
//! just locate the files and their content. A configured path reads every
//! entry of its folder whose name differs from it only by case
//! (`specs/docs-reconciliation.md` REC-18, REC-20).

use std::path::{Path, PathBuf};

use crate::error::IngestError;

#[derive(Debug, Clone)]
pub struct ExistingDoc {
    /// Path relative to the repo root.
    pub path: PathBuf,
    pub content: String,
}

/// The entries `configured` names under `repo_root`: those of its folder
/// whose name is equal to its last name ignoring case, the exact one included,
/// in byte order (REC-18, REC-20). An entry whose target is missing (a
/// dangling link) is left out; empty when none matches.
#[must_use]
pub fn resolve(repo_root: &Path, configured: &str) -> Vec<PathBuf> {
    let abs = repo_root.join(configured);
    let exact = || {
        if abs.exists() {
            vec![abs.clone()]
        } else {
            Vec::new()
        }
    };
    let (Some(parent), Some(name)) = (abs.parent(), abs.file_name().and_then(|n| n.to_str()))
    else {
        return exact();
    };
    let Ok(entries) = std::fs::read_dir(parent) else {
        return exact();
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
        .filter(|path| path.exists())
        .collect();
    matches.sort();
    matches
}

/// The warnings of the configured paths that match nothing (REC-19), one per
/// path.
#[must_use]
pub fn path_warnings(repo_root: &Path, existing_docs_paths: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    existing_docs_paths
        .iter()
        .filter(|configured| seen.insert(configured.trim_end_matches('/')))
        .filter(|configured| resolve(repo_root, configured).is_empty())
        .map(|configured| {
            format!("existing_docs_paths: `{configured}` matches no file or folder, no existing doc is read from it")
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
        for abs in resolve(repo_root, configured) {
            if abs.is_dir() {
                collect_markdown_in_dir(repo_root, &abs, &mut docs)?;
            } else if is_markdown(&abs) {
                push_doc(repo_root, &abs, &mut docs)?;
            }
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
        assert_eq!(resolve(dir.path(), "nope/README.md"), Vec::<PathBuf>::new());
    }

    #[cfg(unix)]
    #[test]
    fn a_dangling_link_is_skipped_and_warned_of() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::os::unix::fs::symlink(root.join("gone.md"), root.join("readme.md")).unwrap();
        let paths = ["README.md".to_string()];
        assert!(load_existing_docs(root, &paths).unwrap().is_empty());
        assert_eq!(path_warnings(root, &paths).len(), 1);
    }

    #[test]
    fn a_path_given_twice_is_read_and_warned_of_once() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("readme.md"), "# r").unwrap();
        let docs = load_existing_docs(root, &["README.md".into(), "readme.md".into()]).unwrap();
        assert_eq!(docs.len(), 1);
        assert_eq!(
            path_warnings(root, &["docs".into(), "docs/".into()]).len(),
            1
        );
    }
}
