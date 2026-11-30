//! Token accounting of the commands that call the LLM: the provider they
//! share (the usage counter over the heartbeat over `OpenRouter`, so a call
//! the token cap holds back is not logged as a slow LLM) and the recap
//! printed and saved when the command ends.

use std::path::Path;
use std::sync::Arc;

use anyhow::Context;
use retrodoc_core::artifacts::estimate::RunEstimate;
use retrodoc_core::artifacts::usage::{self, RunUsage};
use retrodoc_core::config::{Config, LlmConfig};
use retrodoc_llm::{
    HeartbeatProvider, LlmProvider, OpenRouterProvider, UsageProvider, UsageTracker,
};
use retrodoc_pipeline::usage_log;
use retrodoc_pipeline::{InLanguage, WRITING_PASSES};

/// The LLM provider of a command, counting its calls in `tracker`.
pub fn provider(
    config: &LlmConfig,
    tracker: &UsageTracker,
) -> anyhow::Result<UsageProvider<HeartbeatProvider<OpenRouterProvider>>> {
    let inner =
        OpenRouterProvider::from_config(config).context("could not initialize the LLM provider")?;
    Ok(UsageProvider::new(
        HeartbeatProvider::new(inner),
        tracker.clone(),
    ))
}

/// The provider of every pass, sharing one when two passes have the same
/// settings (`[llm.passes.<name>]` over `[llm]`, ADR 0023). With `[output]
/// language` set, the provider of a writing pass asks in it (ADR 0041).
pub struct PassProviders {
    opened: Vec<(String, Arc<dyn LlmProvider>)>,
}

impl PassProviders {
    /// Builds the providers of `passes` now, so a missing API key stops the
    /// command before any call, naming the pass that needs it.
    ///
    /// # Errors
    ///
    /// Returns an error if a provider cannot be initialized.
    pub fn open(config: &Config, tracker: &UsageTracker, passes: &[&str]) -> anyhow::Result<Self> {
        apply_cap(config, tracker);
        let language = config.output.language_name();
        let mut built: Vec<(LlmConfig, Arc<dyn LlmProvider>)> = Vec::new();
        let mut opened = Vec::new();
        for &pass in passes {
            let pass_config = config.llm.for_pass(pass);
            let shared = built.iter().find(|(known, _)| *known == pass_config);
            let provider = if let Some((_, provider)) = shared {
                Arc::clone(provider)
            } else {
                let provider: Arc<dyn LlmProvider> = Arc::new(
                    provider(&pass_config, tracker)
                        .with_context(|| format!("LLM settings of the `{pass}` pass"))?,
                );
                built.push((pass_config, Arc::clone(&provider)));
                provider
            };
            let provider = match &language {
                Some(language) if WRITING_PASSES.contains(&pass) => {
                    Arc::new(InLanguage::new(provider, language)) as Arc<dyn LlmProvider>
                }
                _ => provider,
            };
            opened.push((pass.to_string(), provider));
        }
        Ok(Self { opened })
    }

    /// Providers given by name, for tests that script the answers of the
    /// LLM.
    #[cfg(test)]
    pub fn from_providers(opened: Vec<(&str, Arc<dyn LlmProvider>)>) -> Self {
        Self {
            opened: opened
                .into_iter()
                .map(|(name, provider)| (name.to_string(), provider))
                .collect(),
        }
    }

    /// The provider of `pass`.
    ///
    /// # Errors
    ///
    /// Returns an error if `pass` was not given to [`PassProviders::open`].
    pub fn get(&self, pass: &str) -> anyhow::Result<&Arc<dyn LlmProvider>> {
        self.opened
            .iter()
            .find(|(name, _)| name == pass)
            .map(|(_, provider)| provider)
            .with_context(|| format!("no LLM provider opened for the `{pass}` pass"))
    }
}

/// Caps `tracker` at `token_cap` of `[llm]` unless `--token-cap` already capped it (CAP-1).
pub fn apply_cap(config: &Config, tracker: &UsageTracker) {
    if let (None, Some(cap)) = (tracker.cap(), config.llm.token_cap) {
        tracker.set_cap(cap.get());
    }
}

/// The provider of the single pass `pass`, for the commands that run one.
///
/// # Errors
///
/// Returns an error if the provider cannot be initialized.
pub fn pass_provider(
    config: &Config,
    tracker: &UsageTracker,
    pass: &str,
) -> anyhow::Result<Arc<dyn LlmProvider>> {
    let providers = PassProviders::open(config, tracker, &[pass])?;
    Ok(Arc::clone(providers.get(pass)?))
}

/// Prints the recap of a command run on `path` and adds the run to
/// `.retrodoc/cache/usage.json`. A failed command that never reached the LLM
/// prints nothing (there is nothing to report); a failed one that did still
/// shows what it spent. A run without any call is not saved. Saving is
/// best effort: it never turns a finished command into a failure. The
/// `estimate` printed before the run (`generate`) is set against it and
/// saved with it when the run succeeded: a failed one never reached the
/// passes it estimated. The run as saved, `None` without any call.
pub fn finish(
    path: &Path,
    command: &str,
    tracker: &UsageTracker,
    succeeded: bool,
    estimate: Option<&RunEstimate>,
) -> Option<RunUsage> {
    tracker.end_pass();
    let estimate = estimate.filter(|_| succeeded);
    let report = tracker.report();
    let calls = report.total().calls;
    if calls == 0 && !succeeded {
        return None;
    }
    print!("\n{}", usage_log::recap_against(&report, estimate));
    if calls == 0 {
        return None;
    }
    let mut run = usage_log::run_usage(command, &chrono::Utc::now().to_rfc3339(), &report);
    run.estimate = estimate.cloned();
    if let Ok(repo_root) = path.canonicalize() {
        if let Err(error) = usage::record_run(&repo_root, run.clone()) {
            tracing::warn!("could not save the usage history: {error}");
        }
    }
    Some(run)
}

#[cfg(test)]
mod tests {
    use super::*;
    use retrodoc_core::artifacts::estimate::Range;
    use retrodoc_core::config::Config;

    fn config(raw: &str) -> Config {
        toml::from_str::<Config>(raw).unwrap()
    }

    // spec: TOK-6, TOK-7 (internal: a run that fails after a call needs an LLM failing mid-run)
    #[test]
    fn a_failed_run_is_saved_without_its_estimate() {
        let dir = tempfile::tempdir().unwrap();
        let tracker = UsageTracker::new();
        tracker.set_pass("brief");
        tracker.record("m", None);
        let estimate = RunEstimate {
            source_files: 1,
            changed_files: None,
            passes: Vec::new(),
            calls: Range::default(),
            prompt_tokens: Range::default(),
            completion_tokens: Range::default(),
        };

        let run = finish(dir.path(), "generate", &tracker, false, Some(&estimate)).unwrap();

        assert_eq!(run.estimate, None);
        assert_eq!(usage::load_history(dir.path())[0].estimate, None);
    }

    #[test]
    fn passes_with_the_same_settings_share_a_provider() {
        std::env::set_var("RETRODOC_TEST_PASS_KEY", "unused");
        let llm = config(
            r#"
            [llm]
            api_key_env = "RETRODOC_TEST_PASS_KEY"
            [llm.passes.domains]
            model = "strong"
            [llm.passes.features]
            model = "strong"
            "#,
        );
        let passes = ["glossary", "domains", "features", "roles"];
        let providers = PassProviders::open(&llm, &UsageTracker::new(), &passes).unwrap();
        let get = |name| providers.get(name).unwrap();
        assert!(Arc::ptr_eq(get("domains"), get("features")));
        assert!(Arc::ptr_eq(get("glossary"), get("roles")));
        assert!(!Arc::ptr_eq(get("glossary"), get("domains")));
        assert!(providers.get("actors").is_err());
    }

    // spec: DLG-3 (internal: which provider a pass gets is not visible from the binary without a server per pass)
    #[test]
    fn with_a_language_only_the_writing_passes_ask_in_it() {
        std::env::set_var("RETRODOC_TEST_PASS_KEY", "unused");
        let passes = [
            "sources",
            "roles",
            "business-files",
            "brief",
            "use-cases",
            "benchmark judge",
        ];
        let plain = config("[llm]\napi_key_env = \"RETRODOC_TEST_PASS_KEY\"\nmodel = \"m\"\n");
        let providers = PassProviders::open(&plain, &UsageTracker::new(), &passes).unwrap();
        for pass in passes {
            assert_eq!(providers.get(pass).unwrap().model(), "m", "{pass}");
        }

        let french = config(
            "[llm]\napi_key_env = \"RETRODOC_TEST_PASS_KEY\"\nmodel = \"m\"\n[output]\nlanguage = \"fr\"\n",
        );
        let providers = PassProviders::open(&french, &UsageTracker::new(), &passes).unwrap();
        let language = |pass| providers.get(pass).unwrap().language().map(str::to_string);
        for pass in ["sources", "roles", "business-files", "benchmark judge"] {
            assert_eq!(language(pass), None, "{pass}");
        }
        for pass in ["brief", "use-cases"] {
            assert_eq!(language(pass).as_deref(), Some("French"), "{pass}");
        }
        assert_eq!(providers.get("brief").unwrap().model(), "m in French");
    }

    #[test]
    fn a_missing_key_names_the_pass_that_needs_it() {
        std::env::set_var("RETRODOC_TEST_PASS_KEY", "unused");
        std::env::remove_var("RETRODOC_TEST_PASS_MISSING");
        let llm = config(
            r#"
            [llm]
            api_key_env = "RETRODOC_TEST_PASS_KEY"
            [llm.passes.domains]
            api_key_env = "RETRODOC_TEST_PASS_MISSING"
            "#,
        );
        let error = PassProviders::open(&llm, &UsageTracker::new(), &["glossary", "domains"])
            .err()
            .expect("the key of `domains` is missing");
        assert!(format!("{error:#}").contains("`domains`"), "{error:#}");
    }
}
