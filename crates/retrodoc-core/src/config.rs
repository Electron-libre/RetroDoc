//! `retrodoc.toml` configuration.
//!
//! The file lives at the root of the analyzed repo and describes the LLM
//! provider (`OpenRouter` in v1) as well as the ingestion settings (paths
//! ignored in addition to `.gitignore`, doc output folder).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::text::fold_latin;

pub const CONFIG_FILE_NAME: &str = "retrodoc.toml";

/// Keys `retrodoc.toml` no longer takes, as `(section, key, why)`: a file that still names one is refused with a
/// message saying so, rather than a bare unknown-field error or a key silently ignored
/// (`specs/pipeline-settings.md`).
const REMOVED_KEYS: &[(&str, &str, &str)] = &[
    (
        "pipeline",
        "body_lines",
        "the reading passes read the files whole (ADR 0027)",
    ),
    ("llm", "batch_chars", FILES_PATH_REMOVED),
];

/// Why the settings of the `files` path of `generate` are refused.
const FILES_PATH_REMOVED: &str =
    "the domains are built from the surface only, the file summaries are gone (ADR 0035)";

/// The providers `init --provider` writes the settings of: `OpenRouter` (the default) and the `DeepSeek` API.
pub const PROVIDERS: &[&str] = &["openrouter", "deepseek"];

/// The model recommended on `OpenRouter`: the `OpenRouter` id of the model every measure ran on
/// (`docs/findings.md`, section 19).
pub const OPENROUTER_MODEL: &str = "deepseek/deepseek-v4.1-flash";

/// The model recommended on the `DeepSeek` API: the model every measure ran on, its alias `deepseek-chat` being
/// this model with the thinking off (`docs/findings.md`, section 19).
pub const DEEPSEEK_MODEL: &str = "deepseek-flash";

/// The `reasoning_effort` recommended on the `DeepSeek` API: `none` sends the request of the alias
/// `deepseek-chat`, the one every measure ran on; its default (`high`) and `low` think and double the
/// completion tokens (`docs/findings.md`, section 19).
pub const DEEPSEEK_EFFORT: &str = "none";

/// The model recommended on `provider`, written by `init` and read when `retrodoc.toml` names none: the
/// `DeepSeek` one for `deepseek`, the `OpenRouter` one for any other.
#[must_use]
pub fn recommended_model(provider: &str) -> &'static str {
    if provider == "deepseek" {
        DEEPSEEK_MODEL
    } else {
        OPENROUTER_MODEL
    }
}

/// The `reasoning_effort` `init` writes for `provider`: the `DeepSeek` one for `deepseek`, none for any other
/// (the server's default applies).
#[must_use]
pub fn recommended_effort(provider: &str) -> Option<&'static str> {
    (provider == "deepseek").then_some(DEEPSEEK_EFFORT)
}

/// The lines of `[llm]` that `init --provider <provider>` writes, as the errors that point a key to its
/// provider name them: `provider = "…"`, `api_key_env = "…"`, `model = "…"` and, when the provider has one,
/// `reasoning_effort = "…"`.
#[must_use]
pub fn provider_settings(provider: &str) -> String {
    let mut lines = vec![
        format!("`provider = \"{provider}\"`"),
        format!("`api_key_env = \"{}\"`", key_variable(provider)),
        format!("`model = \"{}\"`", recommended_model(provider)),
    ];
    lines.extend(
        recommended_effort(provider).map(|effort| format!("`reasoning_effort = \"{effort}\"`")),
    );
    let last = lines.pop().unwrap_or_default();
    format!("{} and {last}", lines.join(", "))
}

/// The variable `init` writes as the key of `provider`.
#[must_use]
pub fn key_variable(provider: &str) -> &'static str {
    if provider == "deepseek" {
        "DEEPSEEK_API_KEY"
    } else {
        "OPENROUTER_API_KEY"
    }
}

/// The passes that can have their own `[llm.passes.<name>]` section: the
/// names `UsageTracker` counts them under.
pub const PASS_NAMES: &[&str] = &[
    "sources",
    "brief",
    "roles",
    "business-files",
    "contexts",
    "glossary",
    "entry-points",
    "actors",
    "domains",
    "features",
    "use-cases",
    "rules",
    "confidence",
    "reconcile",
    "benchmark judge",
    "ask",
];

/// The passes asked at temperature 0 unless the configuration sets one (ADR 0031,
/// `issues/done/sampling_temperature_for_steadier_runs.md`): the ones that read facts out of the code and the
/// repository, the ones that write the docs, and the map of the contexts. Left to the server's default: the
/// benchmark judge.
pub const ZERO_TEMPERATURE_PASSES: &[&str] = &[
    "sources",
    "contexts",
    "brief",
    "roles",
    "business-files",
    "glossary",
    "entry-points",
    "actors",
    "domains",
    "features",
    "use-cases",
    "rules",
    "confidence",
    "reconcile",
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default, skip_serializing_if = "ProjectConfig::is_empty")]
    pub project: ProjectConfig,
    #[serde(default, deserialize_with = "LlmConfig::deserialize_with_model")]
    pub llm: LlmConfig,
    #[serde(default)]
    pub ingest: IngestConfig,
    #[serde(default)]
    pub output: OutputConfig,
    #[serde(default)]
    pub brief: BriefConfig,
    #[serde(default)]
    pub pipeline: PipelineConfig,
    #[serde(default, skip_serializing_if = "RulesConfig::is_empty")]
    pub rules: RulesConfig,
}

/// `[project]`: what the docs say of the documented application.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    /// The name of the application the web interface shows; unset or blank:
    /// the name of the repository's directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl ProjectConfig {
    fn is_empty(&self) -> bool {
        self.name.is_none()
    }

    /// The name of the application of the repository at `repo_root`: `name`
    /// when set and not blank, else the name of that directory.
    #[must_use]
    pub fn name_or_directory(&self, repo_root: &Path) -> String {
        match self.name.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => name.to_string(),
            _ => repo_root.file_name().map_or_else(
                || repo_root.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            ),
        }
    }
}

/// `[rules]`: what the user puts back of what the rules pass set aside on a judgement of the LLM
/// (`specs/rules-set-aside.md`). In `retrodoc.toml`, not in the cache, so `generate --force` keeps it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulesConfig {
    /// Slugs of the features not to take for features about tests: their rules are stated.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep_features: Vec<String>,
    /// Slugs (`<feature-slug>-<n>`) of the rules the judgement dropped as noise, published anyway.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keep_rules: Vec<String>,
}

impl RulesConfig {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.keep_features.is_empty() && self.keep_rules.is_empty()
    }
}

/// `[pipeline]`: which path `generate` takes (ADR 0020).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PipelineConfig {
    /// What the domains are built from. `surface` (default, ADR 0034): the entities and
    /// the entry points grouped by resource (ADR 0020). `contexts`: the
    /// bounded contexts of `retrodoc contexts` (ADR 0029), each a domain, documented a slice at a time.
    /// `files`, the LLM summaries of the files and directories, was removed (ADR 0035).
    #[serde(default)]
    pub domains_from: DomainsFrom,
    /// `generate` reads the business files once for the glossary and the entry
    /// points (one call answers both, ADR 0028). `false`: each pass reads them
    /// on its own, as before; for a small library, where the joint reading finds
    /// fewer entry points.
    #[serde(default = "default_true")]
    pub business_read: bool,
    /// `generate` states the business rules of each feature after its use cases (one LLM call per
    /// feature, ADR 0021). `false`: no rules, for a cheaper run (the pass is about 40% of the input
    /// tokens of a run).
    #[serde(default = "default_true")]
    pub rules: bool,
    /// `generate` ends by asking the LLM whether the doc sections that match an item cover or
    /// contradict it (`specs/docs-reconciliation.md`, ADR 0033); no call when nothing matches.
    /// `false`: the report only says which items no doc matches.
    #[serde(default = "default_true")]
    pub reconcile: bool,
}

fn default_true() -> bool {
    true
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            domains_from: DomainsFrom::default(),
            business_read: true,
            rules: true,
            reconcile: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DomainsFrom {
    #[default]
    Surface,
    /// The bounded contexts of `contexts.yaml` (ADR 0029), documented a slice at a time.
    Contexts,
}

/// How the product brief (ADR 0019) is used.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BriefConfig {
    /// Also give the features and use cases passes, per unit, the few doc
    /// sections, test descriptions and commit subjects closest to it. On by
    /// default: the replays of `issues/done/brief_injection_experiments.md` showed
    /// merged duplicate features and more business-like use cases, for about
    /// a tenth more prompt tokens.
    #[serde(default = "default_true")]
    pub evidence: bool,
}

impl Default for BriefConfig {
    fn default() -> Self {
        Self { evidence: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlmConfig {
    /// LLM provider: "openrouter" (default) or "deepseek" (its own API; the key
    /// is then read from `DEEPSEEK_API_KEY` unless `api_key_env` names another).
    #[serde(default = "LlmConfig::default_provider")]
    pub provider: String,
    /// Name of the environment variable holding the API key (never the key
    /// itself: this file is versioned alongside the analyzed repo).
    #[serde(default = "LlmConfig::default_api_key_env")]
    pub api_key_env: String,
    /// The model to ask, in the names of `provider`. Unset (or empty): the
    /// [`recommended_model`] of `provider`.
    #[serde(default)]
    pub model: String,
    /// Overrides the chat-completions endpoint `OpenRouterProvider` calls.
    /// Unset: `OpenRouter`'s own endpoint. Set: any server speaking the
    /// same OpenAI-compatible chat-completions wire format — e.g. a local
    /// Ollama/LM Studio/llama.cpp instance — since `OpenRouterProvider`'s
    /// request/response shapes are that same protocol, not `OpenRouter`-
    /// specific. Still not "multi-provider support" (out of scope for v1,
    /// PRODUCT.md "Scope of v1"): the auth model and client stay `OpenRouterProvider`'s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// Sent as `reasoning_effort` with every request when set (e.g.
    /// `"none"`, `"low"`). Lets a "thinking" model (Qwen3, …) skip its
    /// internal reasoning, which is far too slow for `RetroDoc`'s many short
    /// structured calls. Unset: nothing is sent, the server's default applies, except when `model` is unset
    /// too: the recommended effort of the provider then goes with its recommended model ([`recommended_effort`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// The `reasoning_effort` was filled in with the recommended model, not read from the file: it goes with that
    /// model only, a pass that resolves a model of its own does not inherit it.
    #[serde(skip)]
    pub effort_by_default: bool,
    /// Sampling temperature sent with every request when set (0 gives the
    /// steadiest runs). Unset: the passes of [`ZERO_TEMPERATURE_PASSES`] use
    /// 0 and the others send nothing, so the server's default applies. A
    /// server that refuses it is asked again without it. Not part of the
    /// fingerprints: a unit already saved is not redone when it changes
    /// (`generate --force` does).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Per-request HTTP timeout in seconds. Unset: 900 when `base_url` names
    /// a loopback host (`localhost`, `127.0.0.0/8`, `::1`), 120 otherwise. A
    /// slow local model on another machine writing a long structured answer
    /// (several thousand tokens at a few tokens per second) needs it set; a
    /// timeout is not retried, the same prompt would take as long again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<u64>,
    /// Maximum number of LLM calls in flight at once for the passes that
    /// can run them in parallel (use cases, rules, confidence). Unset: 1.
    /// A single local model gains little; a hosted one (`OpenRouter`) a lot,
    /// within its rate limits (429s are retried with backoff).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concurrency: Option<usize>,
    /// Ask the server to constrain JSON answers to a schema (`response_format`).
    /// Unset: `true`. A server that rejects it is detected (the request is sent
    /// again without the schema); `false` never sends it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structured_output: Option<bool>,
    /// The most tokens (prompt and completion, as the servers report them) one
    /// command may spend: a call that would pass it is refused and the command
    /// stops, `generate` resuming on the next run (`specs/token-cap.md`). The
    /// flag `--token-cap` wins over it. Unset: no cap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_cap: Option<std::num::NonZeroU64>,
    /// Settings of single passes (`[llm.passes.<name>]`, names in
    /// [`PASS_NAMES`]), each key falling back to this section (ADR 0023).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub passes: BTreeMap<String, PassLlmConfig>,
}

/// `[llm.passes.<name>]`: the keys of `[llm]`, each optional, that one pass
/// changes. Spend a strong model on the few framing passes and a cheap or
/// local one on the many extraction passes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassLlmConfig {
    pub provider: Option<String>,
    pub api_key_env: Option<String>,
    pub model: Option<String>,
    /// An empty string drops the `[llm]` `base_url`: the provider's own
    /// endpoint is used.
    pub base_url: Option<String>,
    pub reasoning_effort: Option<String>,
    pub temperature: Option<f32>,
    pub timeout_secs: Option<u64>,
    pub concurrency: Option<usize>,
    pub structured_output: Option<bool>,
}

impl LlmConfig {
    /// The settings of the pass `name`: `[llm]` with the keys of
    /// `[llm.passes.<name>]` on top. A pass that names no `api_key_env`
    /// keeps the key variable of `[llm]` while it calls the endpoint of
    /// `[llm]` or a server of its own for the same provider, and uses the
    /// variable of its provider once it calls another provider's own endpoint
    /// or a server of its own for another provider. The result has no
    /// `passes` of its own.
    #[must_use]
    pub fn for_pass(&self, name: &str) -> LlmConfig {
        let mut config = LlmConfig {
            passes: BTreeMap::new(),
            ..self.clone()
        };
        if config.temperature.is_none() && ZERO_TEMPERATURE_PASSES.contains(&name) {
            config.temperature = Some(0.0);
        }
        let Some(pass) = self.passes.get(name) else {
            return config;
        };
        let pass_model = pass
            .model
            .as_deref()
            .filter(|model| !model.trim().is_empty());
        let other_provider = pass
            .provider
            .as_ref()
            .filter(|provider| **provider != self.provider);
        if let Some(provider) = &pass.provider {
            config.provider.clone_from(provider);
        }
        match pass.base_url.as_deref() {
            Some("") => config.base_url = None,
            Some(url) => config.base_url = Some(url.to_string()),
            None => {}
        }
        // The key variable of `[llm]` goes with its endpoint: a pass that
        // leaves it for a provider's own endpoint, or for another provider's
        // server, reads the variable of its provider.
        let own_endpoint_left =
            config.base_url.is_none() && (self.base_url.is_some() || other_provider.is_some());
        let other_provider_server = other_provider.is_some() && config.base_url != self.base_url;
        if let Some(value) = &pass.api_key_env {
            config.api_key_env.clone_from(value);
        } else if own_endpoint_left || other_provider_server {
            config.api_key_env = Self::default_api_key_env();
        }
        let other_provider = other_provider.filter(|_| config.base_url.is_none());
        if config.effort_by_default && (pass_model.is_some() || other_provider.is_some()) {
            // The effort filled in with the model of `[llm]` goes with that model only.
            config.reasoning_effort = None;
            config.effort_by_default = false;
        }
        if let Some(model) = pass_model {
            config.model = model.to_string();
        } else if let Some(provider) = other_provider {
            // The model of `[llm]` is in the names of its provider; a local server keeps it.
            config.model = recommended_model(provider).to_string();
            if config.reasoning_effort.is_none() {
                config.reasoning_effort = recommended_effort(provider).map(String::from);
            }
        }
        if pass.reasoning_effort.is_some() {
            config.reasoning_effort.clone_from(&pass.reasoning_effort);
        }
        config.temperature = pass.temperature.or(config.temperature);
        config.timeout_secs = pass.timeout_secs.or(config.timeout_secs);
        config.concurrency = pass.concurrency.or(config.concurrency);
        config.structured_output = pass.structured_output.or(config.structured_output);
        config
    }

    /// The names under `[llm.passes]` that are no pass.
    fn unknown_passes(&self) -> Vec<&str> {
        self.passes
            .keys()
            .map(String::as_str)
            .filter(|name| !PASS_NAMES.contains(name))
            .collect()
    }
}

impl LlmConfig {
    fn default_provider() -> String {
        "openrouter".to_string()
    }
    fn default_api_key_env() -> String {
        "OPENROUTER_API_KEY".to_string()
    }

    /// The settings of `provider` that `init` writes: its recommended model and its key variable.
    #[must_use]
    pub fn for_provider(provider: &str) -> Self {
        Self {
            provider: provider.to_string(),
            api_key_env: key_variable(provider).to_string(),
            model: recommended_model(provider).to_string(),
            reasoning_effort: recommended_effort(provider).map(String::from),
            ..Self::default()
        }
    }

    /// `[llm]` as written, a missing or empty `model` read as the recommended model of its provider, with its
    /// recommended effort when it names none.
    fn deserialize_with_model<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        let mut config = Self::deserialize(deserializer)?;
        if config.model.trim().is_empty() {
            config.model = recommended_model(&config.provider).to_string();
            if config.reasoning_effort.is_none() {
                config.reasoning_effort = recommended_effort(&config.provider).map(String::from);
                config.effort_by_default = config.reasoning_effort.is_some();
            }
        }
        Ok(config)
    }
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: Self::default_provider(),
            api_key_env: Self::default_api_key_env(),
            model: OPENROUTER_MODEL.to_string(),
            base_url: None,
            reasoning_effort: None,
            effort_by_default: false,
            temperature: None,
            timeout_secs: None,
            concurrency: None,
            structured_output: None,
            token_cap: None,
            passes: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestConfig {
    /// Extra patterns to ignore, in addition to `.gitignore` (gitignore syntax).
    #[serde(default)]
    pub extra_ignore: Vec<String>,
    /// Existing Markdown documentation files or folders to take as input; the
    /// last name of a path is matched whatever its case, and the commands that
    /// ingest warn of a path that matches nothing.
    #[serde(default = "IngestConfig::default_existing_docs_paths")]
    pub existing_docs_paths: Vec<String>,
    /// Analyse at most this many source files (`generate --max-files`
    /// overrides): the best ranked by file role, git history and how many
    /// files mention them; the rest is left out and listed in the report.
    /// Unset: every source file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_files: Option<usize>,
}

impl IngestConfig {
    fn default_existing_docs_paths() -> Vec<String> {
        vec!["docs".to_string(), "README.md".to_string()]
    }
}

impl Default for IngestConfig {
    fn default() -> Self {
        Self {
            extra_ignore: Vec::new(),
            existing_docs_paths: Self::default_existing_docs_paths(),
            max_files: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    /// Output folder for the generated docs, relative to the repo root.
    #[serde(default = "OutputConfig::default_docs_dir")]
    pub docs_dir: String,
    /// The language the generated docs are written in: a name sent as written, or a two-letter tag of
    /// [`LANGUAGE_TAGS`]. Unset: the model picks it (ADR 0041).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// The two-letter tags `[output] language` takes for their English name, with the native name
/// their tag is also found from (DLG-9).
pub const LANGUAGE_TAGS: &[(&str, &str, &str)] = &[
    ("en", "English", "English"),
    ("fr", "French", "Français"),
    ("de", "German", "Deutsch"),
    ("es", "Spanish", "Español"),
    ("it", "Italian", "Italiano"),
    ("pt", "Portuguese", "Português"),
    ("nl", "Dutch", "Nederlands"),
];

/// The line `init` writes, commented out, under `[output]`.
fn language_example() -> String {
    let tags: Vec<&str> = LANGUAGE_TAGS.iter().map(|(tag, ..)| *tag).collect();
    format!(
        "# language = \"French\"  # the language of the generated docs: a name, or {}\n",
        tags.join(", ")
    )
}

/// Folder of the functional documentation, under the docs dir.
pub const FUNCTIONAL_DIR: &str = "functional";
/// Folder of `RetroDoc`'s own files (coverage report, run metadata), under
/// the docs dir. Neither it nor [`FUNCTIONAL_DIR`] must be fed back as
/// existing documentation on the next run.
pub const META_DIR: &str = "_retrodoc";

/// Whether `subtag` is the region of a language tag: two letters or three digits (`FR`, `419`).
fn is_region(subtag: &str) -> bool {
    (subtag.len() == 2 && subtag.chars().all(|c| c.is_ascii_alphabetic()))
        || (subtag.len() == 3 && subtag.chars().all(|c| c.is_ascii_digit()))
}

impl OutputConfig {
    fn default_docs_dir() -> String {
        "docs".to_string()
    }

    /// The name of the language the docs are written in, as the prompts give it: a tag of
    /// [`LANGUAGE_TAGS`] becomes its name, any other value is kept trimmed. `None` when unset or blank.
    #[must_use]
    pub fn language_name(&self) -> Option<String> {
        let value = self.language.as_deref()?.trim();
        if value.is_empty() {
            return None;
        }
        // A tag, or a known name in any case, gives one spelling: `french` and `fr` don't redo the passes.
        let name = LANGUAGE_TAGS
            .iter()
            .find(|(tag, name, _)| {
                tag.eq_ignore_ascii_case(value) || name.eq_ignore_ascii_case(value)
            })
            .map_or(value, |(_, name, _)| name);
        Some(name.to_string())
    }

    /// The two-letter tag of [`LANGUAGE_TAGS`] of the language the docs are written in, found from
    /// its tag, its English or native name in any case and accents, or a regional tag (`fr-FR`,
    /// `fr_FR`, `es-419`) by its first two letters (DLG-9): `None` when unset or when the language
    /// has no tag.
    #[must_use]
    pub fn language_tag(&self) -> Option<&'static str> {
        // A tag is already its English name here.
        let value = fold_latin(&self.language_name()?);
        let regional = value
            .split_once(['-', '_'])
            .filter(|(_, region)| is_region(region))
            .map(|(tag, _)| tag);
        LANGUAGE_TAGS
            .iter()
            .find(|(tag, english, native)| match regional {
                Some(base) => *tag == base,
                None => english.eq_ignore_ascii_case(&value) || fold_latin(native) == value,
            })
            .map(|(tag, ..)| *tag)
    }

    /// The directories `RetroDoc` writes its docs into, relative to the repo root.
    #[must_use]
    pub fn generated_dirs(&self) -> [PathBuf; 2] {
        let docs_dir = Path::new(&self.docs_dir);
        [docs_dir.join(FUNCTIONAL_DIR), docs_dir.join(META_DIR)]
    }
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            docs_dir: Self::default_docs_dir(),
            language: None,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("config file not found: {0}")]
    NotFound(String),
    #[error("error reading {path}: {source}")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("error writing {path}: {source}")]
    Write {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid TOML config: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("{setting} was removed: {why}; {fix} in retrodoc.toml")]
    Removed {
        setting: String,
        why: &'static str,
        fix: &'static str,
    },
    #[error("[output] language is empty; name a language (\"French\") or delete the line in retrodoc.toml")]
    EmptyLanguage,
    #[error("unknown pass in [llm.passes]: {}; valid names: {}", .0.join(", "), PASS_NAMES.join(", "))]
    UnknownPass(Vec<String>),
    #[error("could not serialize TOML: {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// The error for the first removed setting `raw` still names, if any: a key of [`REMOVED_KEYS`], or a
/// setting of the removed `files` path (ADR 0035).
fn removed_setting(raw: &str) -> Option<ConfigError> {
    let table: toml::Table = toml::from_str(raw).ok()?;
    let section = |name: &str| table.get(name).and_then(toml::Value::as_table);
    let removed = |setting: String, why, fix| ConfigError::Removed { setting, why, fix };
    if let Some(&(name, key, why)) = REMOVED_KEYS
        .iter()
        .find(|(name, key, _)| section(name).is_some_and(|t| t.contains_key(*key)))
    {
        return Some(removed(format!("[{name}] {key}"), why, "delete the line"));
    }
    if section("pipeline")
        .and_then(|t| t.get("domains_from"))
        .and_then(toml::Value::as_str)
        == Some("files")
    {
        return Some(removed(
            "[pipeline] domains_from = \"files\"".to_string(),
            FILES_PATH_REMOVED,
            "delete the line or set domains_from = \"surface\"",
        ));
    }
    let passes = section("llm")
        .and_then(|t| t.get("passes"))
        .and_then(toml::Value::as_table)?;
    if passes.contains_key("repo-map") {
        return Some(removed(
            "[llm.passes.repo-map]".to_string(),
            FILES_PATH_REMOVED,
            "delete the section",
        ));
    }
    passes
        .iter()
        .find(|(_, pass)| {
            pass.as_table()
                .is_some_and(|t| t.contains_key("batch_chars"))
        })
        .map(|(name, _)| {
            removed(
                format!("[llm.passes.{name}] batch_chars"),
                FILES_PATH_REMOVED,
                "delete the line",
            )
        })
}

impl Config {
    /// Loads the config from `<repo_root>/retrodoc.toml`.
    ///
    /// # Errors
    ///
    /// Returns an error if the file is missing, unreadable, or its TOML
    /// content is invalid or names a removed setting.
    pub fn load(repo_root: &Path) -> Result<Self, ConfigError> {
        let raw = Self::read(repo_root)?;
        if let Some(error) = removed_setting(&raw) {
            return Err(error);
        }
        let config: Config = toml::from_str(&raw)?;
        let unknown = config.llm.unknown_passes();
        if !unknown.is_empty() {
            return Err(ConfigError::UnknownPass(
                unknown.into_iter().map(str::to_string).collect(),
            ));
        }
        if config.output.language.is_some() && config.output.language_name().is_none() {
            return Err(ConfigError::EmptyLanguage);
        }
        Ok(config)
    }

    /// The `[ingest]` and `[output]` of `<repo_root>/retrodoc.toml`, the other sections left to their
    /// defaults: how a saved run is read again (its files and its docs), whatever settings were removed
    /// since it was made (ADR 0035).
    ///
    /// # Errors
    ///
    /// Returns an error if the file is missing, unreadable, or its TOML content or those two sections are
    /// invalid.
    pub fn load_ingest_and_output(repo_root: &Path) -> Result<Self, ConfigError> {
        Self::load_sections(repo_root, &["ingest", "output"])
    }

    /// The `[rules]` of `<repo_root>/retrodoc.toml`: what a saved run put back of what the rules pass set
    /// aside, whatever settings of the other sections were removed since it was made (ADR 0035).
    ///
    /// # Errors
    ///
    /// Returns an error if the file is missing, unreadable, or its TOML content or `[rules]` is invalid.
    pub fn load_rules(repo_root: &Path) -> Result<RulesConfig, ConfigError> {
        Ok(Self::load_sections(repo_root, &["rules"])?.rules)
    }

    /// The `sections` of `<repo_root>/retrodoc.toml`, the others left to their defaults.
    fn load_sections(repo_root: &Path, sections: &[&str]) -> Result<Self, ConfigError> {
        let table: toml::Table = toml::from_str(&Self::read(repo_root)?)?;
        let kept: toml::Table = table
            .into_iter()
            .filter(|(section, _)| sections.contains(&section.as_str()))
            .collect();
        Ok(toml::Value::Table(kept).try_into()?)
    }

    /// The text of `<repo_root>/retrodoc.toml`.
    fn read(repo_root: &Path) -> Result<String, ConfigError> {
        let path = repo_root.join(CONFIG_FILE_NAME);
        if !path.exists() {
            return Err(ConfigError::NotFound(path.display().to_string()));
        }
        fs::read_to_string(&path).map_err(|source| ConfigError::Read {
            path: path.display().to_string(),
            source,
        })
    }

    /// Writes the default config to `<repo_root>/retrodoc.toml`.
    /// Fails if the file already exists (see `force` on the CLI side to overwrite).
    ///
    /// # Errors
    ///
    /// Returns an error if the file already exists without `force`, or if
    /// writing to disk fails.
    pub fn write_default(repo_root: &Path, force: bool) -> Result<Self, ConfigError> {
        Self::write_for_provider(repo_root, "openrouter", force)
    }

    /// Writes the default config to `<repo_root>/retrodoc.toml`, its `[llm]` the settings of `provider`
    /// ([`LlmConfig::for_provider`]).
    ///
    /// # Errors
    ///
    /// Returns an error if the file already exists without `force`, or if
    /// writing to disk fails.
    pub fn write_for_provider(
        repo_root: &Path,
        provider: &str,
        force: bool,
    ) -> Result<Self, ConfigError> {
        let path = repo_root.join(CONFIG_FILE_NAME);
        if path.exists() && !force {
            return Err(ConfigError::Write {
                path: path.display().to_string(),
                source: std::io::Error::new(
                    std::io::ErrorKind::AlreadyExists,
                    "retrodoc.toml already exists (use --force to overwrite)",
                ),
            });
        }
        let config = Config {
            llm: LlmConfig::for_provider(provider),
            ..Config::default()
        };
        let raw = with_language_example(&toml::to_string_pretty(&config)?);
        fs::write(&path, raw).map_err(|source| ConfigError::Write {
            path: path.display().to_string(),
            source,
        })?;
        Ok(config)
    }
}

/// `raw` with [`language_example`] at the end of its `[output]` section.
fn with_language_example(raw: &str) -> String {
    let Some(start) = raw.find("[output]\n") else {
        return raw.to_string();
    };
    let end = raw[start..]
        .find("\n\n")
        .map_or(raw.len(), |blank| start + blank + 1);
    format!("{}{}{}", &raw[..end], language_example(), &raw[end..])
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: WEB-62 (internal: the name is resolved before the server starts, which a test would have to stop)
    #[test]
    fn the_application_is_named_by_the_project_key_else_by_its_directory() {
        let root = Path::new("/work/shop");
        let named = |name: Option<&str>| ProjectConfig {
            name: name.map(String::from),
        };
        assert_eq!(
            named(Some(" Shop & Co ")).name_or_directory(root),
            "Shop & Co"
        );
        assert_eq!(named(Some("  ")).name_or_directory(root), "shop");
        assert_eq!(named(None).name_or_directory(root), "shop");
        let config: Config = toml::from_str("[project]\nname = \"Shop\"\n").unwrap();
        assert_eq!(config.project.name_or_directory(root), "Shop");
        assert!(!toml::to_string(&Config::default())
            .unwrap()
            .contains("[project]"));
    }

    #[test]
    fn default_config_roundtrips_through_toml() {
        let config = Config::default();
        let raw = toml::to_string_pretty(&config).unwrap();
        let parsed: Config = toml::from_str(&raw).unwrap();
        assert_eq!(parsed.llm.provider, config.llm.provider);
        assert_eq!(parsed.llm.model, config.llm.model);
        assert_eq!(parsed.output.docs_dir, config.output.docs_dir);
    }

    // spec: RSA-6 (internal: the parsed settings are a library value no command prints)
    #[test]
    fn the_corrections_of_the_rules_pass_are_read_from_retrodoc_toml_and_init_writes_none() {
        let raw = r#"
            [rules]
            keep_features = ["email-verification"]
            keep_rules = ["orders-2"]
        "#;
        let parsed: Config = toml::from_str(raw).unwrap();
        assert_eq!(parsed.rules.keep_features, ["email-verification"]);
        assert_eq!(parsed.rules.keep_rules, ["orders-2"]);
        // The config file is not under `.retrodoc/cache/`, the only folder `--force` clears.
        assert!(!CONFIG_FILE_NAME.contains(".retrodoc"));
        assert!(!toml::to_string_pretty(&Config::default())
            .unwrap()
            .contains("[rules]"));
        assert!(toml::from_str::<Config>("[rules]\nkeep = []\n").is_err());
    }

    #[test]
    fn partial_toml_falls_back_to_defaults() {
        let raw = r#"
            [llm]
            model = "openai/gpt-4o"
        "#;
        let parsed: Config = toml::from_str(raw).unwrap();
        assert_eq!(parsed.llm.model, "openai/gpt-4o");
        assert_eq!(parsed.llm.provider, "openrouter");
        assert_eq!(parsed.output.docs_dir, "docs");
    }

    // spec: SET-1 (internal: the parsed settings are a library value no command prints)
    #[test]
    fn the_rules_pass_is_on_unless_turned_off_and_has_its_own_llm_section() {
        assert!(Config::default().pipeline.rules);
        let none: Config = toml::from_str("[pipeline]\ndomains_from = \"surface\"").unwrap();
        assert!(none.pipeline.rules);
        let off: Config = toml::from_str("[pipeline]\nrules = false").unwrap();
        assert!(!off.pipeline.rules);
        assert!(Config::default().pipeline.reconcile);
        assert!(
            !toml::from_str::<Config>("[pipeline]\nreconcile = false")
                .unwrap()
                .pipeline
                .reconcile
        );
        let on: Config =
            toml::from_str("[pipeline]\nrules = true\n[llm.passes.rules]\nmodel = \"big\"")
                .unwrap();
        assert!(on.pipeline.rules);
        assert_eq!(on.llm.for_pass("rules").model, "big");
    }

    // spec: SET-6 (internal: the default is a parse of retrodoc.toml, no command shows it without an LLM run)
    #[test]
    fn the_domains_come_from_the_surface_unless_another_path_is_named() {
        assert_eq!(
            Config::default().pipeline.domains_from,
            DomainsFrom::Surface
        );
        let none: Config = toml::from_str("[llm]\nmodel = \"m\"").unwrap();
        assert_eq!(none.pipeline.domains_from, DomainsFrom::Surface);
        let contexts: Config = toml::from_str("[pipeline]\ndomains_from = \"contexts\"").unwrap();
        assert_eq!(contexts.pipeline.domains_from, DomainsFrom::Contexts);
        // Kept when the config is written back.
        let raw = toml::to_string_pretty(&contexts).unwrap();
        let again: Config = toml::from_str(&raw).unwrap();
        assert_eq!(again.pipeline.domains_from, DomainsFrom::Contexts);
        // `init` writes the key, so a user sees which path the run takes and where to change it.
        let dir = tempfile::tempdir().unwrap();
        Config::write_default(dir.path(), false).unwrap();
        let written = fs::read_to_string(dir.path().join(CONFIG_FILE_NAME)).unwrap();
        assert!(written.contains("domains_from = \"surface\""), "{written}");
    }

    // spec: SET-2 (internal: the parsed settings are a library value no command prints)
    #[test]
    fn init_writes_the_default_settings_with_the_rules_on() {
        let dir = tempfile::tempdir().unwrap();
        Config::write_default(dir.path(), false).unwrap();
        let read = Config::load(dir.path()).unwrap();
        assert_eq!(read.pipeline, PipelineConfig::default());
        assert!(read.pipeline.rules);
    }

    // spec: SET-14 (internal: the parsed settings are a library value no command prints)
    #[test]
    fn pass_keeps_the_key_variable_of_the_provider_of_llm() {
        let llm = toml::from_str::<Config>(
            "[llm]\nprovider = \"deepseek\"\napi_key_env = \"MY_DS_KEY\"\n\
             [llm.passes.roles]\nprovider = \"deepseek\"\n\
             [llm.passes.domains]\nprovider = \"openrouter\"\n\
             [llm.passes.brief]\ntimeout_secs = 60\n\
             [llm.passes.contexts]\nprovider = \"openrouter\"\n\
             base_url = \"https://openrouter.ai/api/v1/chat/completions\"\n\
             [llm.passes.actors]\nbase_url = \"http://localhost:8080/v1\"\n",
        )
        .unwrap()
        .llm;
        assert_eq!(llm.for_pass("roles").api_key_env, "MY_DS_KEY");
        assert_eq!(llm.for_pass("brief").api_key_env, "MY_DS_KEY");
        assert_eq!(llm.for_pass("domains").api_key_env, "OPENROUTER_API_KEY");
        assert_eq!(llm.for_pass("contexts").api_key_env, "OPENROUTER_API_KEY");
        assert_eq!(llm.for_pass("actors").api_key_env, "MY_DS_KEY");

        let local = toml::from_str::<Config>(
            "[llm]\nprovider = \"openrouter\"\nbase_url = \"http://localhost:11435/v1\"\n\
             api_key_env = \"LOCAL_KEY\"\n\
             [llm.passes.domains]\nprovider = \"openrouter\"\nbase_url = \"\"\n\
             [llm.passes.brief]\nprovider = \"deepseek\"\n",
        )
        .unwrap()
        .llm;
        assert_eq!(local.for_pass("domains").api_key_env, "OPENROUTER_API_KEY");
        assert_eq!(local.for_pass("brief").api_key_env, "LOCAL_KEY");
    }

    // spec: SET-12 (internal: the parsed settings are a library value no command prints)
    #[test]
    fn no_model_key_reads_the_recommended_model_of_the_provider() {
        let read = |raw: &str| toml::from_str::<Config>(raw).unwrap().llm;
        assert_eq!(read("").model, "deepseek/deepseek-v4.1-flash");
        assert_eq!(
            read("[llm]\nprovider = \"openrouter\"\n").model,
            "deepseek/deepseek-v4.1-flash"
        );
        let deepseek = read("[llm]\nprovider = \"deepseek\"\n");
        assert_eq!(
            (
                deepseek.model.as_str(),
                deepseek.reasoning_effort.as_deref()
            ),
            ("deepseek-flash", Some("none"))
        );
        let effort = read("[llm]\nprovider = \"deepseek\"\nreasoning_effort = \"high\"\n");
        assert_eq!(effort.reasoning_effort.as_deref(), Some("high"));
        assert_eq!(read("").reasoning_effort, None);
        let kept = "[llm]\nprovider = \"openrouter\"\nmodel = \"anthropic/claude-sonnet-4.5\"\n";
        assert_eq!(read(kept).model, "anthropic/claude-sonnet-4.5");
        let alias = read("[llm]\nprovider = \"deepseek\"\nmodel = \"deepseek-chat\"\n");
        assert_eq!(
            (alias.model.as_str(), alias.reasoning_effort),
            ("deepseek-chat", None)
        );
        assert_eq!(Config::default().llm.model, "deepseek/deepseek-v4.1-flash");

        let passes = read(
            "[llm]\nmodel = \"x/strong\"\n\
             [llm.passes.brief]\nprovider = \"deepseek\"\n\
             [llm.passes.domains]\nprovider = \"openrouter\"\n\
             [llm.passes.roles]\nprovider = \"deepseek\"\nmodel = \"deepseek-v4-pro\"\n",
        );
        let brief = passes.for_pass("brief");
        assert_eq!(
            (brief.model.as_str(), brief.reasoning_effort.as_deref()),
            ("deepseek-flash", Some("none"))
        );
        assert_eq!(passes.for_pass("roles").reasoning_effort, None);
        let filled = read(
            "[llm]\nprovider = \"deepseek\"\n\
             [llm.passes.domains]\nprovider = \"openrouter\"\n\
             [llm.passes.roles]\nmodel = \"deepseek-v4-pro\"\n\
             [llm.passes.brief]\ntimeout_secs = 60\n",
        );
        let domains = filled.for_pass("domains");
        assert_eq!(
            (domains.model.as_str(), domains.reasoning_effort),
            ("deepseek/deepseek-v4.1-flash", None)
        );
        assert_eq!(filled.for_pass("roles").reasoning_effort, None);
        assert_eq!(
            filled.for_pass("brief").reasoning_effort.as_deref(),
            Some("none")
        );
        let set = read(
            "[llm]\nreasoning_effort = \"low\"\n[llm.passes.brief]\nprovider = \"deepseek\"\n",
        );
        assert_eq!(
            set.for_pass("brief").reasoning_effort.as_deref(),
            Some("low")
        );
        assert_eq!(passes.for_pass("domains").reasoning_effort, None);
        assert_eq!(passes.for_pass("domains").model, "x/strong");
        assert_eq!(passes.for_pass("roles").model, "deepseek-v4-pro");
        assert_eq!(passes.for_pass("glossary").model, "x/strong");

        let blank = read("[llm]\nmodel = \"\"\n[llm.passes.brief]\nmodel = \" \"\n");
        assert_eq!(blank.model, "deepseek/deepseek-v4.1-flash");
        assert_eq!(
            blank.for_pass("brief").model,
            "deepseek/deepseek-v4.1-flash"
        );

        let local = read(
            "[llm]\nbase_url = \"http://localhost:11434/v1/chat/completions\"\nmodel = \"qwen3:8b\"\n\
             [llm.passes.brief]\nprovider = \"deepseek\"\n\
             [llm.passes.roles]\nprovider = \"deepseek\"\nbase_url = \"\"\n",
        );
        assert_eq!(local.for_pass("brief").model, "qwen3:8b");
        assert_eq!(local.for_pass("roles").model, "deepseek-flash");
    }

    // spec: DLG-1 (internal: the absence of a key is read before any pass runs)
    #[test]
    fn no_language_key_reads_no_language() {
        let config: Config = toml::from_str("[output]\ndocs_dir = \"docs\"").unwrap();
        assert_eq!(config.output.language_name(), None);
        assert_eq!(Config::default().output.language_name(), None);
        let raw = toml::to_string_pretty(&Config::default()).unwrap();
        assert!(!raw.contains("\nlanguage"), "{raw}");
    }

    // spec: DLG-2 (internal: the resolved name is what the prompts are given, tested through them in the CLI)
    #[test]
    fn a_language_is_a_name_or_a_common_two_letter_tag() {
        let read = |value: &str| {
            let raw = format!("[output]\nlanguage = \"{value}\"");
            toml::from_str::<Config>(&raw)
                .unwrap()
                .output
                .language_name()
        };
        assert_eq!(read("French").as_deref(), Some("French"));
        assert_eq!(read("fr").as_deref(), Some("French"));
        assert_eq!(read("french").as_deref(), Some("French"));
        assert_eq!(read("DE").as_deref(), Some("German"));
        assert_eq!(read("pt").as_deref(), Some("Portuguese"));
        assert_eq!(
            read(" Brazilian Portuguese ").as_deref(),
            Some("Brazilian Portuguese")
        );

        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(CONFIG_FILE_NAME),
            "[output]\nlanguage = \" \"\n",
        )
        .unwrap();
        let message = Config::load(dir.path()).unwrap_err().to_string();
        assert!(message.contains("[output] language"), "{message}");
    }

    #[test]
    fn the_tag_of_a_language_is_found_from_its_name_or_its_tag() {
        let tag = |value: Option<&str>| {
            OutputConfig {
                docs_dir: "docs".into(),
                language: value.map(str::to_string),
            }
            .language_tag()
        };
        assert_eq!(tag(Some("French")), Some("fr"));
        assert_eq!(tag(Some("FR")), Some("fr"));
        assert_eq!(tag(Some("german")), Some("de"));
        assert_eq!(tag(Some("Japanese")), None);
        assert_eq!(tag(None), None);
    }

    // spec: DLG-9 (internal: the tag and the name are read from the config before any page or prompt)
    #[test]
    fn the_tag_of_a_language_is_found_from_its_native_name_or_a_regional_tag() {
        let output = |value: &str| OutputConfig {
            docs_dir: "docs".into(),
            language: Some(value.to_string()),
        };
        for (value, expected) in [
            ("Français", Some("fr")),
            ("francais", Some("fr")),
            ("FRANÇAIS", Some("fr")),
            ("Franc\u{327}ais", Some("fr")),
            ("Deutsch", Some("de")),
            ("espanol", Some("es")),
            ("Italiano", Some("it")),
            ("Português", Some("pt")),
            ("nederlands", Some("nl")),
            ("fr-FR", Some("fr")),
            ("fr_FR", Some("fr")),
            ("pt-BR", Some("pt")),
            (" EN-us ", Some("en")),
            ("es-419", Some("es")),
            ("en-dash", None),
            ("it_whatever", None),
            ("zh-TW", None),
            ("Nihongo", None),
            ("fr-", None),
            ("french-ish", None),
        ] {
            assert_eq!(output(value).language_tag(), expected, "{value}");
        }
        assert_eq!(
            output("Français").language_name().as_deref(),
            Some("Français")
        );
        assert_eq!(output("pt-BR").language_name().as_deref(), Some("pt-BR"));
    }

    // spec: DLG-6 (internal: the file init writes is read here, the binary adds nothing to it)
    #[test]
    fn init_writes_the_language_key_commented_out() {
        let dir = tempfile::tempdir().unwrap();
        Config::write_default(dir.path(), false).unwrap();
        let written = fs::read_to_string(dir.path().join(CONFIG_FILE_NAME)).unwrap();
        let output = &written[written.find("[output]").unwrap()..];
        assert!(output.contains("\n# language = \"French\""), "{written}");
        assert_eq!(
            Config::load(dir.path()).unwrap().output.language_name(),
            None
        );
    }

    // spec: SET-4 (internal: every removed key and parse error is tried on the parser, one binary run each would be slow)
    #[test]
    fn a_removed_key_stops_the_load_with_a_message_naming_it() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(CONFIG_FILE_NAME),
            "[pipeline]\nrules = true\nbody_lines = 5\n",
        )
        .unwrap();
        let message = Config::load(dir.path()).unwrap_err().to_string();
        assert!(
            message.contains("[pipeline] body_lines was removed"),
            "{message}"
        );
        assert!(message.contains("delete the line"), "{message}");
    }

    /// The message `Config::load` gives for `raw`, which must fail.
    fn load_error(raw: &str) -> String {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(CONFIG_FILE_NAME), raw).unwrap();
        Config::load(dir.path()).unwrap_err().to_string()
    }

    // spec: SET-8 (internal: the refusal is a parse of retrodoc.toml, the same for every command)
    #[test]
    fn a_setting_of_the_removed_files_path_stops_the_load_with_a_message_naming_it() {
        let message = load_error("[pipeline]\ndomains_from = \"files\"\nrules = true\n");
        assert!(
            message.contains("[pipeline] domains_from = \"files\" was removed"),
            "{message}"
        );
        assert!(message.contains("ADR 0035"), "{message}");
        assert!(message.contains("domains_from = \"surface\""), "{message}");
        let message = load_error("[llm]\nmodel = \"m\"\nbatch_chars = 1000\n");
        assert!(
            message.contains("[llm] batch_chars was removed"),
            "{message}"
        );
        assert!(message.contains("delete the line"), "{message}");
        let message = load_error("[llm.passes.repo-map]\nconcurrency = 8\n");
        assert!(
            message.contains("[llm.passes.repo-map] was removed"),
            "{message}"
        );
        assert!(message.contains("delete the section"), "{message}");
        let message = load_error("[llm.passes.domains]\nbatch_chars = 0\n");
        assert!(
            message.contains("[llm.passes.domains] batch_chars was removed"),
            "{message}"
        );
    }

    // spec: SET-4 (internal: every removed key and parse error is tried on the parser, one binary run each would be slow)
    #[test]
    fn a_mistyped_key_keeps_the_position_of_the_parse_error() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(CONFIG_FILE_NAME),
            "[pipeline]\ndomains_from = \"surface\"\nrulez = true\n",
        )
        .unwrap();
        let message = Config::load(dir.path()).unwrap_err().to_string();
        assert!(message.contains("line 3"), "{message}");
    }

    // spec: SET-3 (internal: the parsed settings are a library value no command prints)
    #[test]
    fn the_business_files_are_read_once_unless_turned_off() {
        assert!(Config::default().pipeline.business_read);
        let other: Config = toml::from_str("[pipeline]\nrules = false").unwrap();
        assert!(other.pipeline.business_read);
        let off: Config = toml::from_str("[pipeline]\nbusiness_read = false").unwrap();
        assert!(!off.pipeline.business_read);
    }

    #[test]
    fn an_unknown_domains_from_or_pipeline_key_is_a_config_error() {
        assert!(toml::from_str::<Config>("[pipeline]\ndomains_from = \"magic\"").is_err());
        assert!(toml::from_str::<Config>("[pipeline]\ndomain_from = \"surface\"").is_err());
    }

    // spec: SET-5 (internal: the default is a parse of retrodoc.toml, no command shows it without an LLM run)
    #[test]
    fn the_evidence_of_each_unit_is_on_unless_turned_off() {
        assert!(Config::default().brief.evidence);
        let none: Config = toml::from_str("").unwrap();
        assert!(none.brief.evidence);
        let other: Config = toml::from_str("[brief]\n").unwrap();
        assert!(other.brief.evidence);
        let off: Config = toml::from_str("[brief]\nevidence = false").unwrap();
        assert!(!off.brief.evidence);
    }

    #[test]
    fn a_pass_overrides_only_the_keys_it_names() {
        let raw = r#"
            [llm]
            model = "local"
            base_url = "http://localhost:11434/v1"
            concurrency = 2

            [llm.passes.domains]
            model = "strong"
            base_url = ""
            timeout_secs = 600

            [llm.passes.use-cases]
            concurrency = 8
        "#;
        let llm = toml::from_str::<Config>(raw).unwrap().llm;
        let domains = llm.for_pass("domains");
        assert_eq!(domains.model, "strong");
        assert_eq!(domains.base_url, None);
        assert_eq!(domains.timeout_secs, Some(600));
        assert_eq!(domains.concurrency, Some(2));
        assert!(domains.passes.is_empty());
        let use_cases = llm.for_pass("use-cases");
        assert_eq!(use_cases.model, "local");
        assert_eq!(
            use_cases.base_url.as_deref(),
            Some("http://localhost:11434/v1")
        );
        assert_eq!(use_cases.concurrency, Some(8));
        // A pass without a section changes nothing.
        assert_eq!(llm.for_pass("glossary").model, "local");
    }

    #[test]
    fn the_zero_temperature_passes_are_passes() {
        for pass in ZERO_TEMPERATURE_PASSES {
            assert!(PASS_NAMES.contains(pass), "{pass} is no pass");
        }
    }

    #[test]
    fn the_temperature_is_set_in_llm_and_overridden_by_a_pass() {
        let raw = r"
            [llm]
            temperature = 0.0

            [llm.passes.domains]
            temperature = 0.7
        ";
        let llm = toml::from_str::<Config>(raw).unwrap().llm;
        assert_eq!(llm.for_pass("glossary").temperature, Some(0.0));
        assert_eq!(llm.for_pass("domains").temperature, Some(0.7));
        // Unset: 0 for the extraction and writing passes, the server's default for the others.
        let unset = LlmConfig::default();
        assert_eq!(unset.for_pass("entry-points").temperature, Some(0.0));
        assert_eq!(unset.for_pass("domains").temperature, Some(0.0));
        assert_eq!(unset.for_pass("benchmark judge").temperature, None);
        let pass: Config = toml::from_str("[llm.passes.glossary]\ntemperature = 0.5").unwrap();
        assert_eq!(pass.llm.for_pass("glossary").temperature, Some(0.5));
    }

    // spec: CTX-1 (internal: the map and split calls take the provider of this pass config; the request body needs a server to read)
    #[test]
    fn the_map_of_the_contexts_is_asked_at_temperature_0_unless_set() {
        assert_eq!(
            LlmConfig::default().for_pass("contexts").temperature,
            Some(0.0)
        );
        let set: Config = toml::from_str("[llm.passes.contexts]\ntemperature = 0.7").unwrap();
        assert_eq!(set.llm.for_pass("contexts").temperature, Some(0.7));
    }

    #[test]
    fn a_pass_changing_the_provider_takes_its_key_variable() {
        let raw = r#"
            [llm.passes.brief]
            provider = "deepseek"
            [llm.passes.roles]
            provider = "deepseek"
            api_key_env = "MY_KEY"
        "#;
        let llm = toml::from_str::<Config>(raw).unwrap().llm;
        assert_eq!(llm.for_pass("brief").api_key_env, "OPENROUTER_API_KEY");
        assert_eq!(llm.for_pass("brief").provider, "deepseek");
        assert_eq!(llm.for_pass("roles").api_key_env, "MY_KEY");
    }

    #[test]
    fn an_unknown_pass_or_key_is_a_config_error() {
        let dir = tempfile::tempdir().unwrap();
        let write = |raw: &str| fs::write(dir.path().join(CONFIG_FILE_NAME), raw).unwrap();
        write("[llm.passes.domain]\nmodel = \"x\"");
        let error = Config::load(dir.path()).unwrap_err().to_string();
        assert!(
            error.contains("domain") && error.contains("use-cases"),
            "{error}"
        );
        write("[llm.passes.domains]\nmodle = \"x\"");
        assert!(matches!(
            Config::load(dir.path()),
            Err(ConfigError::Parse(_))
        ));
        write("[llm.passes.domains]\nmodel = \"x\"");
        assert!(Config::load(dir.path()).is_ok());
    }

    #[test]
    fn a_config_without_passes_serializes_none() {
        let raw = toml::to_string_pretty(&Config::default()).unwrap();
        assert!(!raw.contains("passes"), "{raw}");
    }
}
