---
priority: low
why: 'a comfort of reading and review; no behaviour changes'
---
# Split the configuration of retrodoc-core along its sections

# Goal
`crates/retrodoc-core/src/config.rs` holds 1,277 lines (2026-11-30), over the file size limit of 800: the removed
settings and their errors, the `[llm]` settings and the passes, the `[ingest]`, `[output]`, `[pipeline]`, `[brief]`
and `[rules]` sections, the writing of the default file, and their tests. Split it along those seams with no
behaviour change: `just check` stays green.

# Findings
* 2026-11-30: 1,145 lines before `issues/done/default_model_for_the_beta.md`, 1,277 after (the recommended models per
  provider); `cardinal run file-size` lists it.

# Approach
1. A `config/` module: one file per section (`llm.rs` with the recommended models, `removed.rs` for the removed
   settings), `mod.rs` keeping `Config`, its loading and writing; the tests next to what they test.
2. The move in a deliverable of its own (a move that also edits counts twice).

# Resources
* `crates/retrodoc-core/src/config.rs`, `docs/crates/core-ingest.md`, `issues/done/split_largest_files.md` (the way
  the earlier splits were cut).
