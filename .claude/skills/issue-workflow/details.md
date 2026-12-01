# Work an issue: details

The cases `SKILL.md` leaves out, read when one of them comes up.

## Resume

The cases of step 0 beyond a validated plan to continue:

- A `Queue:` line in `## Decisions`, `Plan: validated` and a plan of that queue not all ticked: resume the queue
  ("Drive a queue").
- `Plan: proposed`: the plan was never validated: redo the stop of step 2.
- The issue changes a capability whose spec is missing, still `draft` with no validated requirements, or not named
  in its `# Specs` section: write the spec as step 1 says, keeping `# Tracking` as it is, and validate it (step 2)
  first.
- The deliverables left, added to what `cardinal run deliverable-size <base commit>` counts, exceed the size limit of
  step 1: back to the stop of step 2, with the split proposed.

## Advisor

When an advisor tool is available, consult it at these moments:

- the plan written in `# Tracking`, before the stop of step 2 (on a resume or a re-stop, only if the plan changed);
- a test or a check still red after a fix (step 3.3 or 3.5), before trying another approach;
- after the `update-docs` of the whole issue, before its `high` review;
- the stale plan check of a queue that finds an overlap ("Drive a queue"), before going on.

Follow the advice unless a step fails empirically or primary evidence (code, test output, the spec) contradicts it;
then consult once more to reconcile. The advisor never replaces a review or a stop. No minimum number of calls.

## Close

What `cardinal run close-issue issues/<name>.md` does and prints: it moves the issue to `issues/done/`, rewrites
`issues/<name>.md` to `issues/done/<name>.md` in every other document that cites it (relative Markdown links
included) and stages the move and those edits. Commit them with a bare `git commit`, never a `git add` of the old
path, which git refuses. A file it names `staged before the close:` goes in too: unstage it first unless it belongs
to the close; one named `not staged:` held changes of yours and stays out.

When it was the last open issue of its milestone, `close-issue` sets that milestone `done` itself and prints
`milestone <name> done in <document>` (never edit the `State:` line yourself: the commit gate lets only the tool's
edit through). On that line, propose a release to the user: on the trunk, once they agree and the close is
committed, `skill:release` (its stops included), or, in a project that turned that skill off, the steps
`cardinal run release <version>` prints; on another branch, the release waits for the merge, prepared on the trunk
by a session in the main worktree (the steering UI marks the milestone awaiting its release).

## Pick the next issue

To know which issue comes next, run `cardinal run next-issue` (the first ready issue, its `depends_on` all done, that
no claim, branch or worktree has taken) instead of reading the issue files. An issue is taken when a session claimed
it, a branch named after its stem exists or a worktree has it checked out, and stays so while its close waits for a
merge (`Merge pending:`); never start a taken or a `Blocked:` one; `Every open issue is taken.` or `No ready issue`
means there is nothing to start. An `On hold:` one (an `on_hold` key, or a milestone with an `On hold:` field) waits
for the user: handed one, give its reason and start only once they lift the hold or confirm, never while it is also
`blocked by`. Reordering the issues is the user's call (`skill:prioritize-issues`).

## A sync that adds a hook

After a `cardinal sync` that adds a hook, run `cardinal check` at once and the install it prints: the live hooks call
the installed `cardinal`, and one it refuses blocks every command, the install included.

## Review waiver

Only the user can waive the review of step 3.5, with `cardinal run waive-review`: it creates the waiver of the current
worktree (also in a linked worktree, where the waiver is per worktree). Never create that file nor run that tool
yourself. Deny rules of `.claude/settings.json` refuse it, its `just` alias and an edit of the file; naming them (commit
message, `grep`) is fine.

## Split an issue

An issue over the size limit of step 1 is cut where its parts can be delivered and closed alone (a launcher, then
the tools moved to it, then the cleanup), each under the limit. The cuts are proposed to the user before any file
is written. The first cut keeps the original file (at creation, the name of the whole): its Goal, Approach and plan
are narrowed to it, its Findings stay. Each other cut is a new issue written with steps 1 to 4 of
`skill:create-issue` (not its commit and deliver steps), citing the first in `# Findings`, with the priority of the
first and the cut it needs in `depends_on`; an open issue that depended on the first names the cut it needs. A split at step 2 takes the
deliverables of the other cuts out of the plan, and the new plan is validated again. In a linked worktree, write
no cut: stop and leave the split to the user in the main worktree, where `next-issue` sees it.

## Worktree

An issue usually runs in the main worktree, on the trunk. For parallel work the user opens another worktree on a
branch they pick, with `git worktree add` or `cardinal run worktree open <name>` (creates `../<repo>-<name>` on a branch
`<name>`), and launches a plain `claude` there or opens it as an editor project. Not `claude --worktree`, nor `EnterWorktree` from another
session: Claude Code then isolates the session and refuses every command it cannot prove stays in the worktree.
Several issues may share a worktree, one after the other; the worktree outlives them.

- **Claim**: `issue-claim` writes the ref `refs/cardinal/claims/<stem>` for the session (`CLAUDE_CODE_SESSION_ID`);
  `cardinal run next-issue` then skips the issue in every worktree. It takes back a claim of the same session, or of the same
  worktree whose session ended; `next-issue` prints the command that resumes it there. A new claim needs the worktree clean outside `issues/`. `cardinal run issue-claim
  --release <stem>` deletes a `working` claim whose process is gone, only when the user gives the issue up.
- **Lock**: the `workspace-lock` hooks keep one live session per worktree; a second one has its edits and commands
  refused. A crashed session's lock is freed when its process is gone, and the lock of a session with no work in
  progress (a clean worktree, no issue claimed) goes to the next session that acts; one Claude Code continued in a
  fork goes to that fork, and back to the first session when the user returns to it. A project that never runs two
  sessions in one worktree turns the feature `workspace-lock` off; the claim stays.
- **Hooks** act on the work tree of their `cwd` (`lint-gate`, `review-gate`; `format-code` formats the project of the
  edited file); `cardinal run` finds the `cardinal.toml` of the worktree and runs the tools of the revision it pins
  (with a local source, those of the worktree's own crate). The session's project is the worktree: its hooks are
  declared by the worktree's own `.claude/settings.json`, so a hook a branch adds runs at once in that session.

## Merge back

On a branch other than the trunk, once the user agreed to close the issue:

1. `cardinal run close-issue issues/<name>.md` on the branch: the claim becomes `merge pending` until the trunk holds the
   close. Commit what it staged (the move with the last tracking and what it rewrote, the milestone it set `done`
   included) with a bare `git commit` and a message from `skill:commit-message`, as "Close the issue" of `SKILL.md` says; the commit needs no review.
2. Run `cardinal check`: when it names a hook the installed `cardinal` refuses (the branch adds a subcommand the
   hooks call), run the install it prints before going on. After the merge the hooks of the main worktree
   call it too, and one the installed `cardinal` refuses blocks every command, the install included.
3. Read the `merge_back` of `[project]` in `.claude/cardinal.toml`; a value other than `"local"` or
   `"pull-request"` is a stop: report it to the user, push nothing.
   `"local"`: push nothing and open no pull request. Run `cardinal run rebase-issue <stem>` with no stop: the user's
   agreement to close is the go for it. It prints `already holds` when the trunk is an ancestor of the branch; it
   rebases an unpushed branch another merged issue left behind, settling the lines both sides only added (the lists
   of the roadmap). When it rebased, run `cardinal run project-check` and `cardinal check` again, and fix what fails
   in a commit of its own before going on. When it refuses (a pushed branch, a conflict it names, aborted), stop and
   report its line: the conflict is settled with the user. Then stop and print the merge for the user to run in the
   main worktree, `git merge --ff-only <branch>` (or the key `f` of `cardinal-ui` on the issue); never run it yourself
   from the linked worktree.
   `"pull-request"` or no key: push the branch to the remote the trunk tracks (`git push -u <remote> <branch>`), then, with the host's CLI (`gh`
   on GitHub: `gh pr list --head <branch>`), open the pull request to the trunk when the branch has none, titled after
   the issue, its body the summary of the deliverables; with one, the push updated it. Report its URL. No remote or no
   CLI of the host: stop and print what is left to the user (the push, the pull request, or `git merge --ff-only
   <branch>` in the main worktree).
   Never rebase a pushed branch unasked. The review and the merge are `skill:review-pull-request`'s and
   `skill:merge-pull-request`'s, which the user starts in this worktree; the report names them, or, in a project that
   turned them off (feature `pull-request`), leaves them to the host or the user.
   No link to the next issue here: the `issues/` of the worktree is the branch's.

`close-issue` refuses an issue of another worktree named by path. `cardinal run worktree close` refuses inside the worktree it would remove, and a branch whose work is not
on the main branch unless `--force`.

## Drive a queue

When the user hands over the next few issues ("the next 2 issues", "chain the queue"), the session drives them one
after the other, with no orchestrator subagent (ADR 0026): the reviews, the gates and the claims work as for one issue.
A queue holds 3 issues at most, the number the user gave if smaller.

1. **Take**: on a clean worktree, run `cardinal run next-issue`, claim the issue it offers (`cardinal run issue-claim`), and
   repeat until the queue is full: a claimed issue is skipped, so the next run offers the next ready one, never a
   blocked one. Take every claim before writing any file (a new claim needs a clean worktree, CLM-9).
2. **Prepare**: step 1 for each issue, in order. Each plan adds to its `## Decisions` a line `Rests on:` naming the
   spec ids, ADRs and files it reads or changes, and a line `Queue: <stem>, <stem>...` naming the queue in order.
3. **One grouped stop**: the stop of step 2 for every issue at once, the links and summaries issue by issue, then one
   questions table numbered across the queue, with the mode of each issue. Cross the `Rests on:` of each plan with
   what the plans before it change, and raise each overlap as a question (keep, drop the issue from the queue,
   reorder). Ask also whether to close each issue as soon as it is done (recommended: `delivered-quality` then counts
   the work of each issue apart; else one close request at the end). The stop is grouped, never lifted. Apply the
   answers and sign each plan as step 2 says; a dropped issue keeps `Plan: proposed`, loses its own `Queue:` line and leaves those of the others.
   Then commit the issue files and the spec and ADR drafts of the whole queue in one commit, after its `low` review,
   so no draft of a later issue sits in the diff of an earlier one. That commit is the base of the queue: the last one
   that changed the `Queue:` line (`git log -1 --format=%H -G '^- Queue:' -- issues/<stem>.md`). Free the claim of a dropped issue last: read it (`git cat-file -p
   refs/cardinal/claims/<stem>`) and, only when it names your session, delete it by compare-and-swap (`git
   update-ref -d refs/cardinal/claims/<stem> <value read>`).
4. **Chain**: steps 3.1 to 3.8 of each issue in the mode recorded for it, its `high` review included; the end of an
   issue gives no final summary nor close request (step 7 does), and closes it at once when the user agreed to.
   Before the next issue, check that `cardinal run project-check` is green, the commits of the issue are in `git log` and its
   `# Tracking` is ticked.
5. **Stale plan check**, before each issue after the first: cross the files of `git diff --name-only <base of the
   queue>..HEAD` and the decisions the issues done added with the `Rests on:` of this one, and reread what overlaps.
   No overlap: go. An overlap without impact: note it in `## Decisions` and go. An overlap that changes the plan: stop
   the chain, set the issue back to `Plan: proposed` and do its own step 2 stop; the issues done stay committed. Once
   the user validates it, the chain goes on with it, then the next ones, each with its own check; dropped, it leaves
   the queue as in point 3.
6. **Stops the chain**: the stops of the Autonomous mode, plus a stale plan.
7. **Final report**: a table `issue | commits | state` (`done`, `closed`, `stopped: <why>`, `not started`), then,
   unless they are closed already, one request to close the issues done; on the user's agreement, close each as
   "Close the issue" of `SKILL.md` says, one commit per close.

**Resume**: an issue whose `## Decisions` holds a `Queue:` line belongs to a queue: after a compaction, a `/clear` or a
resumed session, take the first issue of that line whose plan is not all ticked, run the stale plan check if another
issue of the queue is done, and go on with the chain. Every plan of the line ticked: the queue is over, the issue is
resumed alone (step 0 of `SKILL.md`), its close asked as there.
