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
