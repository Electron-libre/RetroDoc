---
priority: high
why: 'the goal of the beta is feedback; the reviews testers already make in the web interface are the most precise one, and they stay on their machine'
---
# Export the reviews of a tester as anonymous feedback

# Goal
A tester marks each domain, feature and use case validated, wrong or to review in `retrodoc ui`
(`.retrodoc/reviews.json`), but these verdicts never leave their machine, and their application is often private.
Expected: a command that writes a feedback file a tester can read then attach to their report, with the counts of
verdicts per kind of section, against the confidence scores, the language and size of the application, the model
and the tokens of the run, and no name, text or path of their application.

# Findings
* 2026-11-30: the reviews and edits are stored in `.retrodoc/reviews.json` and `.retrodoc/edits.json`
  (`specs/section-review.md`, `specs/section-edit.md`); the debt dashboard already shows the share reviewed.
* 2026-11-30: `.retrodoc/cache/usage.json` keeps the tokens of the last runs.

# Approach
1. List the figures the author needs from a tester (what `read_by_someone_who_knows_the_application` turns into
   findings) and check each is anonymous.
2. A command (name to choose at the plan, e.g. `retrodoc feedback`) writes a JSON or Markdown file and prints it, no
   LLM call, nothing sent over the network.
3. Candidate: the comments of the reviews, opt-in only, as they may name the application.

# Specs
* A new spec `specs/feedback-export.md`, written at step 1.

# Milestone
A public beta

# Resources
* `specs/section-review.md`, `specs/section-edit.md`, `specs/debt-view.md`, `docs/crates/docs.md`.
* `issues/read_by_someone_who_knows_the_application.md`: the grid of its findings.

# Hints
* A test that reads the exported file of a fixture with known names and checks none of them appears.

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
A `retrodoc feedback` command, no LLM nor network, writes `.retrodoc/feedback.json` (and prints it): verdict counts and
one anonymous row per review (kind, status, scores, outdated, edited), the source files per extension, the tokens of
the last `generate`; comments opt-in (`--comments`). Out of scope: sending it, past runs. Spec: `specs/feedback-export.md`.

## Plan
1. [x] Feedback model: `retrodoc-docs::feedback` builds the anonymous `Feedback` from the docs, the reviews, the edits,
   `source-hashes.json` and `usage.json`; verified by unit tests on a fixture with known names; makes true FBK-3 to
   FBK-8, FBK-12, FBK-13, FBK-16. (autonomous)
2. [x] Command: `retrodoc feedback [--output] [--comments]` writes the file aside then renames it, prints it, warns of
   the comments, fails with no docs or an unreadable `reviews.json`, plus docs (README, `docs/crates/`); verified by
   CLI tests through the binary with the fake LLM; makes true FBK-1, FBK-2, FBK-9, FBK-10, FBK-11, FBK-14, FBK-15, FBK-H1, FBK-H2. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 2da2e1ed4ed6b723576b4de4108da45ce5fc6e7c
- Format: indented JSON; default path `.retrodoc/feedback.json`, `--output` otherwise; size = source files per extension only (answers 1 a, 2 a, 3 a).

## Summary of deliverable 1
done: `retrodoc-docs::feedback` builds the anonymous feedback (counts per kind, rows, size, run); `audit::sections_of`
extracted and shared.

| check | result |
|---|---|
| tests | `cargo test -p retrodoc-docs feedback`: 8 passed; `project-check` passes |
| lint | clippy pedantic clean |
| specs | `check-specs` clean for FBK (draft) |
| docs | `docs/crates/docs.md`, `lib.rs` doc |
| code review | `/code-review low`: no findings |

red: FBK-3, FBK-4, FBK-5, FBK-6, FBK-7, FBK-8, FBK-13, FBK-16: `not yet implemented: red` (stub of `feedback`); the
sort test (FBK-12) passed on the stub, `row_order` being written before.

Code review: no findings

not verified: none.
decisions needed: none.

## Summary of deliverable 2
done: `retrodoc feedback [--output] [--comments]` writes the feedback aside then renames it, prints it, warns of the
comments; README, `ARCHITECTURE.md` §3 and §7, `docs/crates/render-mcp-cli.md`, `CLAUDE.md`; spec `accepted`.

| check | result |
|---|---|
| tests | `feedback_export`: 5 passed; `project-check` passes |
| lint | clippy pedantic clean |
| specs | `check-specs` clean, FBK accepted, every requirement traced |
| docs | README, ARCHITECTURE, render-mcp-cli, CLAUDE.md |
| code review | `/code-review low`: no findings |

red: FBK-H1, FBK-H2, FBK-1, FBK-2, FBK-8, FBK-9, FBK-10, FBK-11, FBK-14, FBK-15: `error: unrecognized subcommand 'feedback'`

Code review: no findings

not verified: none.
decisions needed: none.
