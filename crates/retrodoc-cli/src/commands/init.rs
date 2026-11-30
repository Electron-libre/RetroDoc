use std::path::PathBuf;

use anyhow::Context;
use retrodoc_core::config::{key_variable, Config, CONFIG_FILE_NAME, PROVIDERS};

use super::workspace::repo_root;

/// The options of `retrodoc init`.
#[derive(Debug, clap::Args)]
pub struct InitArgs {
    /// Root of the repo to document (default: current directory).
    #[arg(long, default_value = ".")]
    path: PathBuf,
    /// Overwrite an existing `retrodoc.toml`.
    #[arg(long)]
    force: bool,
    /// The provider of your API key: writes its recommended model and the variable of its key.
    #[arg(long, default_value = "openrouter", value_parser = clap::builder::PossibleValuesParser::new(PROVIDERS))]
    provider: String,
}

pub fn run(args: &InitArgs) -> anyhow::Result<()> {
    let InitArgs {
        path,
        force,
        provider,
    } = args;
    let (provider, force) = (provider.as_str(), *force);
    let repo_root = repo_root(path)?;
    retrodoc_ingest::check_repository(&repo_root)?;

    Config::write_for_provider(&repo_root, provider, force).with_context(|| {
        format!(
            "could not write {} into {}",
            CONFIG_FILE_NAME,
            repo_root.display()
        )
    })?;

    println!(
        "{} created in {}. Set the {} environment variable before `retrodoc generate`.",
        CONFIG_FILE_NAME,
        repo_root.display(),
        key_variable(provider)
    );
    Ok(())
}
