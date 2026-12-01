# Agent harness

Most of it is shared with the other projects and copied here by `cardinal sync` from the central repository, Cardinal
(skills other than `smoke-test` and `quality-benchmark`, which stay RetroDoc's own and whose scripts are tested by `just test-skill-scripts`, `cardinal/*.just`, `AGENTS.md`,
`specs/README.md`, `.github/workflows/cardinal.yml`, `.github/install_cardinal.sh`). The hooks and checkers are no longer
scripts copied into the project: they are tools of the `cardinal` binary, run as `cardinal run <tool>` (`cardinal run` lists
them) with the binary of the revision `.claude/cardinal.toml` pins. Never edit those copies: `just check-cardinal`
fails when one drifted, and the fix belongs in the central repository. What is specific to RetroDoc is in
`.claude/cardinal.toml` (commit scopes, root documents, roadmap, confidentiality note) and
`.claude/update-docs-map.md` (which documents to update after a change).

The `cardinal` binary (needed by `just check-cardinal`, `just check-specs`, hence `cardinal run project-check`, and by the hooks) is installed from
the central repository (`cargo install --git <source in .claude/cardinal.toml> cardinal --locked`); `cardinal update` moves the
project to the head of the central repository and syncs, `cardinal sync` refreshes the copies.

The attribution is off in `.claude/settings.json` (`"attribution": { "commit": "", "pr": "" }`), so no commit or PR credits Claude.

Hooks in `.claude/settings.json` (`cardinal run <tool>`):
- `format-code` (PostToolUse on Edit/Write): formats the edited file with the project's format command, else
  `cargo fmt --all` after a `.rs` file is edited (RetroDoc sets none, so `cargo fmt`).
- `lint-gate` (Stop): runs the project's lint command, else, if `.rs` files changed,
  `cargo clippy --workspace --all-targets -- -D warnings` (RetroDoc sets none, so clippy);
  on failure the output goes back to the agent, which must fix the code before finishing.
- `language-hint` (Stop): sends the agent back once when its last reply is not in the `user_language` of
  `.claude/cardinal.toml`.
- `review-gate` (review gate): refuses a `git commit` until the `code-review` skill has run on the current diff
  (`record` on PostToolUse `Skill`, `check` on PreToolUse `Bash`, `native` from the git `pre-commit` hook installed by `cardinal sync`).
  The user waives the review of the next commit by creating `claude-review-waived` in the git directory.
- `session-scratch` (SessionStart/SessionEnd): gives each session its own `$TMPDIR` and removes it when the session ends.
- `session-wait` (Stop/Notification mark the wait; UserPromptSubmit, PostToolUse, PostToolUseFailure, SessionEnd the work):
  marks the worktree of a session while it waits for the user.
- `update-notice` (SessionStart): tells the user a newer release of Cardinal is out.

Rules in `.claude/rules/` (loaded by Claude Code in every session): `reports-to-the-user.md`, how the agent
writes what it shows the user (stops, summaries, final report); `user-language.md`, the language of the conversation;
`no-ai-attribution.md`, no AI attribution in commits, pull requests or issues.

Skills in `.claude/skills/`:
- `issue-workflow`: how to work an `issues/*.md` file (reformulate, plan, then per deliverable test, code,
  docs, review, human validation, tracking, commit). Architecture decisions go to `docs/adr/`. `just start-issue` / `just finish-issue`
  give an issue its own git worktree and branch (`cardinal run issue-worktree`). An issue branch reaches the trunk
  through a pull request (`merge_back = "pull-request"` in `.claude/cardinal.toml`): the branch is pushed and a
  pull request opened to `main`.
- `review-pull-request`: review the open pull request of the worktree's branch, then fix and push what it finds.
- `merge-pull-request`: merge the open pull request of the worktree's branch on the user's confirmation, once its
  conflicts are settled and the host's checks pass (`gh pr merge` asks first).
- `create-issue`: write a new `issues/*.md` with the template (Goal, Findings, Approach, Resources, Hints), validated by
  `just check-issue issues/<name>.md`.
- `prioritize-issues`: re-rank the open issues (the `rank` of each issue file; `just next-issue` prints the first)
  from the roadmap, ADRs, history and each issue, with a validation stop.
- `commit-message`: procedure to write a commit message per `conventional-commits.md` (next to the skill), validated by `just check-commit`
  (checks `HEAD`).
- `smoke-test`: end-to-end run on a real repo with the local Ollama and a verdict (`just smoke <repo>`); reads and appends the ledger of measures (`~/retrodoc-runs/LEDGER.md`).
- `quality-benchmark`: quality of the generated docs against a hand-written reference on a public repo, user docs hidden (plus the paths of `benchmark/<repo>/hidden.txt`) then shown, several runs, table with the change since the previous benchmark (`just benchmark benchmark/<repo>/reference.yaml`); reads and appends the same ledger.
- `write-spec`: write or amend a `specs/*.md` (requirements with stable ids, scenarios, non-goals) with the template,
  validated by `just check-specs`; the user validates the spec before the tests are written.
- `release`: prepare a numbered release on the trunk (`cardinal run release`: version, `CHANGELOG.md` section, release
  commit, local tag), the push left to the user.
- `update-docs`: checklist to keep the documentation in sync after a change.
- `audit-code`: audit the code of the whole repository (architecture, size, duplication, dead code, spec coverage,
  drift from the specs and ADRs), then turn the validated findings into issues.
- `audit-instructions`: read the instructions given to the agent over time and propose skills and hooks worth adding, for validation.
- `evaluate-harness`: report whether recent Cardinal revisions made the agent more efficient, the work better and the rules
  better followed, plus the fixed context each revision costs and the skills nobody calls.

Specs (`specs/`, ADR 0032): `cardinal run check-specs` (`just check-specs`, part of `cardinal run project-check`) validates the format of
each spec and fails when an `accepted` spec has a `deterministic` requirement no test cites with `// spec: ID`, or a test
cites an unknown id; it warns when a requirement is proven only by tests under `src` with no `// spec: ID (internal: <reason>)`.
`just spec-coverage` lists the test files that cite no requirement of an accepted spec, largest first.
