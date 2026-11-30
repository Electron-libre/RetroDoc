use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum IngestError {
    #[error("repo not found or invalid at {0}")]
    InvalidRepo(PathBuf),
    /// `dir` is not the root of a Git repository; `root` is the one it is inside, if any (FRE-4, FRE-8).
    #[error(
        "{} is not the root of a Git repository: RetroDoc reads the history of a Git repository{}",
        dir.display(),
        root.as_ref().map_or_else(
            || ". Run it on a clone, or `git init` and commit the code first".to_string(),
            |root| format!(". It is inside the repository at {0}: give `--path {0}`", root.display()),
        )
    )]
    NotARepository { dir: PathBuf, root: Option<PathBuf> },
    #[error("error walking the repo: {0}")]
    Walk(#[from] ignore::Error),
    #[error("git error: {0}")]
    Git(#[from] git2::Error),
    #[error("error reading {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid exclusion pattern \"{pattern}\": {source}")]
    InvalidIgnorePattern {
        pattern: String,
        #[source]
        source: ignore::Error,
    },
}
