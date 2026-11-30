mod commands;

use std::io::IsTerminal;
use std::path::PathBuf;

use clap::{Parser, Subcommand};
use retrodoc_core::artifacts::estimate::RunEstimate;
use retrodoc_llm::UsageTracker;
use tracing_subscriber::fmt::writer::BoxMakeWriter;

/// `RetroDoc` — catch up on a project's documentation debt with AI agents.
#[derive(Debug, Parser)]
#[command(name = "retrodoc", version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// The cap in tokens of a command that calls the LLM (`specs/token-cap.md`).
#[derive(Debug, clap::Args)]
struct TokenCap {
    /// Stop before the tokens of the command (prompt and completion, as the
    /// servers report them) pass N; `generate` resumes on the next run.
    /// Overrides `llm.token_cap`.
    #[arg(long, value_name = "N")]
    token_cap: Option<std::num::NonZeroU64>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Creates a default `retrodoc.toml` at the repo root.
    Init {
        /// Root of the repo to document (default: current directory).
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Overwrite an existing `retrodoc.toml`.
        #[arg(long)]
        force: bool,
    },
    /// Walks the repo (files + git history + existing Markdown docs) and
    /// prints a summary, without writing anything to disk.
    Scan {
        /// Root of the repo to document (default: current directory).
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Runs the pipeline (surface, domains, features, use cases, rules,
    /// confidence), saves the intermediate artifacts under
    /// `.retrodoc/cache/` and writes the docs. Units unchanged since the
    /// last run are not sent to the LLM again.
    Generate {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Preview the docs (files and diffs) without writing them. The
        /// intermediate artifacts in `.retrodoc/cache/` are still updated.
        #[arg(long)]
        dry_run: bool,
        /// Print the estimate of the calls and tokens of the run (printed
        /// anyway before the first LLM call) and stop: no LLM call, nothing
        /// written.
        #[arg(long)]
        estimate: bool,
        /// Ignore the caches and redo every LLM pass from scratch.
        #[arg(long)]
        force: bool,
        /// Skip the confidence pass: use
        /// cases and features stay unscored.
        #[arg(long, conflicts_with = "confidence_sample")]
        no_confidence: bool,
        /// Also ask the LLM about N use cases whose steps all pass the
        /// mechanical checks, evenly spread, as a second opinion; the other
        /// use cases are scored by the checks alone.
        #[arg(long, value_name = "N")]
        confidence_sample: Option<usize>,
        /// Analyse at most N source files: the best ranked by role, git
        /// history and references; the rest is listed in the report.
        /// Overrides `ingest.max_files`. On the default `surface` path the
        /// features and use cases still cover every entry point.
        /// With `[pipeline] domains_from = "contexts"`: the files one run
        /// reads (default 150), a bounded context never being cut.
        #[arg(long, value_name = "N")]
        max_files: Option<usize>,
        /// With `[pipeline] domains_from = "contexts"`: the contexts to
        /// document now, by slug (default: the next ones not done).
        #[arg(long, value_name = "SLUG", value_delimiter = ',')]
        context: Vec<String>,
        #[command(flatten)]
        cap: TokenCap,
    },
    /// Writes the docs from the artifacts of the last `generate` run,
    /// without calling the LLM.
    Render {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Preview the docs (files and diffs) without writing them.
        #[arg(long)]
        dry_run: bool,
    },
    /// Shows the documentation debt report (confidence per domain, weak
    /// sections) from the last `generate` run, without calling the LLM.
    Report {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Identifies the business actors (who uses the application, in business
    /// terms) from the authorization code and the entities, and
    /// saves `.retrodoc/cache/actors.yaml`. Uses the glossary and entry
    /// points of the earlier commands when present.
    Actors {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Ignore the saved list and identify the actors again.
        #[arg(long)]
        force: bool,
    },
    /// Measures the docs of the last `generate` run against a hand-written
    /// reference: sizes, business-language and confidence scores, cost, and
    /// recall and precision of domains and features. No LLM call unless
    /// `--judge`, which asks the model to pair what the names alone leave
    /// unmatched and to rate the narratives (see `issues/done/quality_benchmark.md`).
    Benchmark {
        /// Repository whose last run is measured (a clone, not the original).
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// The reference, e.g. `benchmark/<repo>/reference.yaml`.
        #[arg(long)]
        reference: PathBuf,
        /// The hand-written pairs (default: `matches.yaml` next to the reference).
        #[arg(long)]
        matches: Option<PathBuf>,
        /// Also call the LLM judge.
        #[arg(long)]
        judge: bool,
        /// Score with the judgement saved by an earlier `--judge` (`.retrodoc/benchmark/judge.yaml`)
        /// instead of calling the judge again: no LLM call.
        #[arg(long, conflicts_with = "judge")]
        saved_judge: bool,
        /// With `--saved-judge`, make the judge's second call where the saved judgement lacks it
        /// (a `judge.yaml` saved before it existed), keep the saved pairs and save the new ones.
        #[arg(long, requires = "saved_judge")]
        second_call: bool,
        /// Also write the figures of the run as JSON (for `benchmark-table`).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Prints the table that compares benchmark runs: mean, range and count
    /// of each figure per series (e.g. user docs hidden or shown), and the
    /// change against a previous benchmark. Reads `<dir>/<series>/*.json`
    /// written by `retrodoc benchmark --out`. No LLM call.
    BenchmarkTable {
        dir: PathBuf,
        /// A previous benchmark directory, to show the change.
        #[arg(long)]
        previous: Option<PathBuf>,
    },
    /// Answers a question about the application from the generated
    /// documentation: the LLM reads it with the read-only tools of the MCP
    /// server (and the code and history it cites), then the answer is printed
    /// with the sources it rests on. Needs a `generate` run; settings in
    /// `[llm.passes.ask]`.
    Ask {
        /// The question, in the words of the application.
        question: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Rounds of tool calls before the LLM must answer from what it read.
        #[arg(long, default_value_t = retrodoc_agent::DEFAULT_MAX_ROUNDS)]
        max_rounds: usize,
        #[command(flatten)]
        cap: TokenCap,
    },
    /// Questions the generated documentation in a conversation: each line
    /// read is a question answered like `ask`, after the earlier questions
    /// and answers, until `exit`, `quit` or the end of the input. Settings in
    /// `[llm.passes.ask]`.
    Chat {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Rounds of tool calls per question before the LLM must answer.
        #[arg(long, default_value_t = retrodoc_agent::DEFAULT_MAX_ROUNDS)]
        max_rounds: usize,
        #[command(flatten)]
        cap: TokenCap,
    },
    /// Searches the generated documentation (domains, features, use cases,
    /// glossary) and the collected docs, lexically, from the artifacts of the
    /// last `generate` run. No LLM call: shows what the MCP server will find.
    Search {
        /// What to look for, in the application's own words.
        query: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Maximum number of results (at least 1).
        #[arg(long, default_value_t = retrodoc_docs::search::SEARCH_LIMIT, value_parser = clap::builder::RangedU64ValueParser::<usize>::new().range(1..))]
        limit: usize,
    },
    /// Writes the human reviews of the docs as anonymous feedback for the
    /// authors of `retrodoc` (`.retrodoc/feedback.json`, printed): the verdicts
    /// per kind of section against their scores, the size of the application
    /// and the tokens of the last `generate`, with no name, text or path of the
    /// application. No LLM call, nothing sent.
    Feedback {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Where to write the file, instead of `.retrodoc/feedback.json`.
        #[arg(long)]
        output: Option<PathBuf>,
        /// Also write the comment of each review, which can name the
        /// application.
        #[arg(long)]
        comments: bool,
    },
    /// Serves the generated documentation to LLM agents (Claude Code, Cursor…)
    /// as an MCP server over stdin/stdout. Read-only, no LLM call, needs a
    /// `generate` run. Configure the agent to launch `retrodoc mcp --path
    /// <repo>`.
    Mcp {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Serves the generated documentation in a local web interface: the
    /// domains, features and use cases of the last `generate` run, each with a
    /// form to review and edit it (saved in `.retrodoc/reviews.json` and
    /// `.retrodoc/edits.json`). No LLM call unless `--ask`; the URL is printed
    /// at start.
    Ui {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Address to listen on (`127.0.0.1:0` picks a free port).
        #[arg(long, default_value = commands::ui::DEFAULT_BIND)]
        bind: std::net::SocketAddr,
        /// Serve an ask page that questions the docs with the LLM, like
        /// `chat`, with the settings of `[llm.passes.ask]`.
        #[arg(long)]
        ask: bool,
        /// With `--ask`, rounds of tool calls per question before the LLM must answer.
        #[arg(long, default_value_t = retrodoc_agent::DEFAULT_MAX_ROUNDS)]
        max_rounds: usize,
        #[command(flatten)]
        cap: TokenCap,
    },
    /// Prints the application surface (entities, entry points by resource)
    /// from the saved artifacts, before the entry points `generate` leaves
    /// out. No LLM call; needs the artifacts of `retrodoc glossary` and
    /// `retrodoc entry-points`.
    Surface {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Identifies the stack and assigns a role (entrypoint, model, logic…)
    /// to every file, from one LLM call over the file tree. The rules are
    /// saved in `.retrodoc/cache/roles.yaml` and can be edited by hand.
    Roles {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Ignore the saved rules and identify them again.
        #[arg(long)]
        force: bool,
    },
    /// Writes the product brief (what the application does, for whom, its
    /// main business objects and capabilities) from the non-code evidence:
    /// docs, commits, manifests, schema, translations, tests. Saved in
    /// `.retrodoc/cache/product.yaml`, editable by hand.
    Brief {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Write the brief again (and locate the schema and translations
        /// again), edits included.
        #[arg(long)]
        force: bool,
        /// Only print how much evidence the repository gives, per kind. No
        /// LLM call.
        #[arg(long)]
        signals: bool,
    },
    /// Locates where the business lives (the files and directories that
    /// hold the domain data and rules) from one LLM call over the tree, the
    /// stack, the product brief and cheap evidence. Saved in
    /// `.retrodoc/cache/business-files.yaml`, editable by hand.
    BusinessFiles {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Ask again, edits included.
        #[arg(long)]
        force: bool,
    },
    /// Maps the bounded contexts (vertical slices: entry points, models,
    /// services and rules of one business concept) from the names of the
    /// entry point files and one LLM call. Saved in
    /// `.retrodoc/cache/contexts.yaml`, editable by hand. Needs
    /// `retrodoc roles` first.
    Contexts {
        #[arg(long, default_value = ".")]
        path: PathBuf,
        /// Ask again, edits included.
        #[arg(long)]
        force: bool,
    },
    /// Reads the entry points (routes, commands, jobs, public API…) and
    /// their outputs from the files classified `entrypoint`, and saves
    /// `.retrodoc/cache/entry-points.yaml`. Needs `retrodoc roles` first.
    EntryPoints {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Reads the business files located by `retrodoc business-files` once for
    /// both the entities and the entry points, and saves
    /// `.retrodoc/cache/glossary.yaml` and `.retrodoc/cache/entry-points.yaml`
    /// (what `generate` does before those two passes). Needs `retrodoc roles`
    /// and `retrodoc business-files` first.
    BusinessRead {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Reads the business entities (names, attributes, associations) of the
    /// files located by `retrodoc business-files` (else those classified
    /// `model`) and the vocabulary of the tests, and saves
    /// `.retrodoc/cache/glossary.yaml`. Needs `retrodoc roles` first.
    Glossary {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
}

impl Command {
    /// The counter of the calls of the command, capped by `--token-cap` for the commands that take it.
    fn tracker(&self) -> UsageTracker {
        let tracker = UsageTracker::new();
        if let Command::Generate { cap, .. }
        | Command::Ask { cap, .. }
        | Command::Chat { cap, .. }
        | Command::Ui { cap, .. } = self
        {
            if let Some(token_cap) = cap.token_cap {
                tracker.set_cap(token_cap.get());
            }
        }
        tracker
    }

    /// For a run that leaves a snapshot in the run history, the commit it reads, before it starts.
    fn snapshot(&self) -> Option<commands::history::Head> {
        match self {
            Command::Generate {
                path,
                dry_run: false,
                estimate: false,
                ..
            } => Some(commands::history::head(path)),
            _ => None,
        }
    }

    /// The commands that call the LLM, with the name and repo path their
    /// usage recap is filed under.
    fn counted(&self) -> Option<(&'static str, PathBuf)> {
        match self {
            Command::Generate {
                path,
                estimate: false,
                ..
            } => Some(("generate", path.clone())),
            Command::Roles { path, .. } => Some(("roles", path.clone())),
            Command::Brief { path, .. } => Some(("brief", path.clone())),
            Command::BusinessFiles { path, .. } => Some(("business-files", path.clone())),
            Command::Contexts { path, .. } => Some(("contexts", path.clone())),
            Command::BusinessRead { path } => Some(("business-read", path.clone())),
            Command::Glossary { path } => Some(("glossary", path.clone())),
            Command::EntryPoints { path } => Some(("entry-points", path.clone())),
            Command::Actors { path, .. } => Some(("actors", path.clone())),
            Command::Ask { path, .. } => Some(("ask", path.clone())),
            Command::Chat { path, .. } => Some(("chat", path.clone())),
            Command::Ui {
                path, ask: true, ..
            } => Some(("ui", path.clone())),
            Command::Benchmark {
                path, judge: true, ..
            } => Some(("benchmark", path.clone())),
            _ => None,
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // API keys may live in a `.env` (current directory or a parent); variables already set win.
    let _ = dotenvy::dotenv();
    let cli = Cli::parse();
    init_logs(&cli.command);

    let tracker = cli.command.tracker();
    let mut ending = Ending::of(&cli.command);
    let result = match cli.command {
        Command::Init { path, force } => commands::init::run(&path, force),
        Command::Scan { path } => commands::scan::run(&path),
        Command::Generate {
            path,
            dry_run,
            estimate,
            force,
            no_confidence,
            confidence_sample,
            max_files,
            context,
            ..
        } => {
            let options = commands::generate::GenerateOptions {
                dry_run,
                estimate,
                force,
                confidence: confidence(no_confidence, confidence_sample),
                max_files,
                contexts: context,
            };
            commands::generate::run(&path, &options, &tracker, &mut ending.estimate).await
        }
        Command::Render { path, dry_run } => commands::render::run(&path, dry_run),
        Command::Report { path } => commands::report::run(&path),
        Command::EntryPoints { path } => commands::entry_points::run(&path, &tracker).await,
        Command::BusinessRead { path } => commands::business_read::run(&path, &tracker).await,
        Command::Glossary { path } => commands::glossary::run(&path, &tracker).await,
        Command::Actors { path, force } => commands::actors::run(&path, force, &tracker).await,
        Command::Benchmark {
            path,
            reference,
            matches,
            judge,
            saved_judge,
            second_call,
            out,
        } => {
            let options = commands::benchmark::BenchmarkOptions {
                reference,
                matches,
                judge,
                saved_judge,
                second_call,
                out,
            };
            commands::benchmark::run(&path, &options, &tracker).await
        }
        Command::BenchmarkTable { dir, previous } => {
            commands::benchmark::table(&dir, previous.as_deref())
        }
        Command::Feedback {
            path,
            output,
            comments,
        } => commands::feedback::run(&path, output.as_deref(), comments),
        Command::Mcp { path } => commands::mcp::run(&path).await,
        Command::Ui {
            path,
            bind,
            ask,
            max_rounds,
            ..
        } => {
            let ask = ask.then_some(max_rounds);
            commands::ui::run(&path, bind, ask, &tracker).await
        }
        Command::Ask {
            question,
            path,
            max_rounds,
            ..
        } => commands::ask::run(&path, &question, max_rounds, &tracker).await,
        Command::Chat {
            path, max_rounds, ..
        } => commands::chat::run(&path, max_rounds, &tracker).await,
        Command::Search { query, path, limit } => commands::search::run(&path, &query, limit),
        Command::Surface { path } => commands::surface::run(&path),
        Command::Roles { path, force } => commands::roles::run(&path, force, &tracker).await,
        Command::Brief {
            path,
            force,
            signals,
        } => commands::brief::run(&path, force, signals, &tracker).await,
        Command::BusinessFiles { path, force } => {
            commands::business_files::run(&path, force, &tracker).await
        }
        Command::Contexts { path, force } => commands::contexts::run(&path, force, &tracker).await,
    };
    ending.finish(&tracker, result.is_ok());
    result
}

/// The confidence pass of `generate`: skipped with `--no-confidence`, else with `--confidence-sample`.
fn confidence(no_confidence: bool, sample: Option<usize>) -> commands::generate::Confidence {
    if no_confidence {
        commands::generate::Confidence::Skip
    } else {
        commands::generate::Confidence::Sample(sample)
    }
}

/// Sets the logs up for `command`.
fn init_logs(command: &Command) {
    // The logs go to stdout (plain text when redirected to a file or a pipe: saved logs, smoke
    // test), except for `mcp`, whose stdout carries the protocol.
    let logs_to_stderr = matches!(*command, Command::Mcp { .. });
    let ansi = if logs_to_stderr {
        std::io::stderr().is_terminal()
    } else {
        std::io::stdout().is_terminal()
    };
    let writer = if logs_to_stderr {
        BoxMakeWriter::new(std::io::stderr)
    } else {
        BoxMakeWriter::new(std::io::stdout)
    };
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .without_time()
        .with_writer(writer)
        .with_ansi(ansi)
        .init();
}

/// What the end of a command records, read from the command before it starts: the name and path its cost
/// is filed under ([`Command::counted`]), the commit its snapshot reads ([`Command::snapshot`]), and the
/// estimate `generate` printed before its first call.
struct Ending {
    counted: Option<(&'static str, PathBuf)>,
    snapshot: Option<commands::history::Head>,
    estimate: Option<RunEstimate>,
}

impl Ending {
    fn of(command: &Command) -> Self {
        Self {
            counted: command.counted(),
            snapshot: command.snapshot(),
            estimate: None,
        }
    }

    /// Prints and saves the cost of the command, with its estimate, then, when it succeeded, the snapshot
    /// of the run, if any is asked.
    fn finish(self, tracker: &UsageTracker, succeeded: bool) {
        let Some((name, path)) = self.counted else {
            return;
        };
        let usage =
            commands::usage::finish(&path, name, tracker, succeeded, self.estimate.as_ref());
        if let Some(head) = self.snapshot.filter(|_| succeeded) {
            commands::history::record(&path, head, usage.as_ref());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: WEB-1 (internal: listening on the fixed port in a test would fail whenever it is taken)
    #[test]
    fn the_web_interface_listens_on_this_machine_at_the_default_port() {
        let cli = Cli::try_parse_from(["retrodoc", "ui"]).unwrap();
        let Command::Ui { bind, .. } = cli.command else {
            panic!("not the ui command");
        };
        assert_eq!(bind, "127.0.0.1:8730".parse().unwrap());
    }
}
