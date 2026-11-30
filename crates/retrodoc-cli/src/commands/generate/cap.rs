//! The token cap of `generate` (`specs/token-cap.md`): a run its estimate already puts past the cap does not
//! start, and a run the cap stopped says where, what it did not reach, and that it resumes.

use retrodoc_core::artifacts::estimate::RunEstimate;
use retrodoc_core::config::Config;
use retrodoc_llm::{LlmError, UsageTracker};

use super::super::usage::apply_cap;

/// Caps `tracker` at the key of `config` unless the flag did, then refuses a run whose estimate passes the
/// cap even at its low bound (CAP-5).
///
/// # Errors
///
/// When the low bound of the prompt and completion tokens of `estimate` passes the cap.
pub(super) fn refuse_past_estimate(
    config: &Config,
    tracker: &UsageTracker,
    estimate: &RunEstimate,
) -> anyhow::Result<()> {
    apply_cap(config, tracker);
    let Some(cap) = tracker.cap() else {
        return Ok(());
    };
    let low = estimate.prompt_tokens.low + estimate.completion_tokens.low;
    if low > cap {
        anyhow::bail!(
            "the low bound of the estimate, {low} tokens, passes the token cap of {cap} (`--token-cap`, or \
             `token_cap` in `[llm]` of `retrodoc.toml`): raise the cap to run"
        );
    }
    Ok(())
}

/// `error` with, when the token cap stopped the run, the pass it stopped in, the passes of `estimate` it
/// did not reach and that `generate` resumes (CAP-4); any other error as it is.
pub(super) fn explain(
    error: anyhow::Error,
    tracker: &UsageTracker,
    estimate: Option<&RunEstimate>,
) -> anyhow::Error {
    let capped = error.chain().any(|cause| {
        matches!(
            cause.downcast_ref::<LlmError>(),
            Some(LlmError::TokenCap { .. })
        )
    });
    let Some(stopped) = tracker.refused_pass().filter(|_| capped) else {
        return error;
    };
    let entered: Vec<String> = tracker
        .report()
        .passes
        .into_iter()
        .map(|pass| pass.name)
        .collect();
    let left: Vec<&str> = estimate
        .into_iter()
        .flat_map(|estimate| &estimate.passes)
        .filter(|pass| pass.is_estimated() && !entered.contains(&pass.pass))
        .map(|pass| pass.pass.as_str())
        .collect();
    let left = if left.is_empty() {
        String::new()
    } else {
        format!("; not reached: {}", left.join(", "))
    };
    error.context(format!(
        "the token cap stopped `generate` in the pass `{stopped}`{left}: the units done are kept, and \
         `generate` run again resumes where it stopped"
    ))
}
