use std::path::PathBuf;

use retrodoc_core::cache::CacheError;
use retrodoc_llm::LlmError;

#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("LLM call failed: {0}")]
    Llm(#[from] LlmError),
    #[error("could not read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("could not parse an LLM response as JSON: {source}\n--- raw response ---\n{raw}")]
    ResponseParse {
        raw: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("could not serialize an artifact to JSON: {0}")]
    JsonSerialize(#[from] serde_json::Error),
    #[error("could not serialize an artifact to YAML: {0}")]
    YamlSerialize(#[from] serde_yaml::Error),
    #[error("benchmark reference {path} is unusable: {reason}")]
    InvalidReference { path: PathBuf, reason: String },
    #[error("unknown context `{name}`; the contexts are: {known}")]
    UnknownContext { name: String, known: String },
    #[error(transparent)]
    Cache(#[from] CacheError),
    #[error("artifact unreadable/unwritable at {path}: {source}")]
    ArtifactIo {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl PipelineError {
    /// The key or the credit of the account refuses every call: a pass that goes on without an
    /// answer would leave every pass after it to the same refusal, so it stops instead (FRE-10).
    #[must_use]
    pub fn refuses_every_call(&self) -> bool {
        matches!(self, Self::Llm(error) if error.refuses_every_call())
    }
}
