---
priority: low
why: 'a flaky test makes the project check red now and then; nothing of the product depends on it'
---
# Make the test of the ask page sessions wait for every question it starts

# Goal
`each_browser_session_keeps_its_own_conversation` (`crates/retrodoc-web/tests/ask_page.rs`, WAK-18, WAK-19) fails
now and then, which turns `cardinal run project-check` red for no change of behaviour. It must pass on every run.

# Findings
* 2026-11-25, while working `issues/done/settling_proposes_within_its_first_question.md`: 2 runs of 15 of the test file
  failed at `last_roles(&llm)`: left `[System, User, Assistant, Tool]`, right `[System, User]`.
* Its first `POST /ask` (`question=Hi`, no cookie) starts a question that the test never waits for; its rounds run
  on the shared fake provider while the later questions run, so the last request recorded may be one of its rounds.

# Approach
1. Wait for the question `Hi` to end (`GET /ask/questions/<n>`) before the questions that follow.
2. Or read the roles of the request of the question `By whom?` instead of the last request recorded.

# Resources
* `crates/retrodoc-web/tests/ask_page.rs` (`each_browser_session_keeps_its_own_conversation`, `ask`, `last_roles`).
* `specs/web-ask.md` (WAK-18, WAK-19).

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-27

## Understanding
Make `each_browser_session_keeps_its_own_conversation` deterministic by awaiting the question `Hi` (approach 1) before
the next questions, so no round of it can be the last request recorded. Test-only: no spec, no product change.

## Plan
1. [x] Await the question `Hi`: the test reads its number from the running exchange and `GET /ask/questions/<n>` with
   its cookie before asking the others; verified by 30 runs of the test file in a row, all green; makes true WAK-18,
   WAK-19 on every run. (autonomous)
2. [x] Fixes of the `high` review: the wait shared with `ask` in an `await_ended` helper, the session id read from
   the cookie split once; verified by 30 runs of the test file in a row, all green. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 39e4db498b8054f4ec3916c5bfa22729c80ef386

## Summaries

### Deliverable 1
done: the test awaits the end of the question `Hi` (`GET /ask/questions/<n>` with its cookie) before asking the others.

| check | result |
|---|---|
| tests | `ask_page` file: 30 runs in a row green (3 of 30 red before) |
| lint | clean |
| specs | unchanged, check-specs green |
| docs | none to change (test-only) |
| code review | low, see below |

red: WAK-18, WAK-19: 3 runs of 30 of the test file failed at `last_roles(&llm)`: left `[System, User, Assistant, Tool]`, right `[System, User]`.

Code review: no findings

not verified: nothing.

decisions needed: none.

### Deliverable 2
done: the fixes of the `high` review: `await_ended` shared by `ask` and the test, the cookie split once.

| check | result |
|---|---|
| tests | `ask_page` file: 30 runs in a row green |
| lint | clean |
| specs | unchanged, check-specs green |
| docs | none to change (test-only) |
| code review | low, see below |

red: none (refactor of the test under green tests).

Code review: no findings

The `high` review gave 3 nits: the copied wait and the double split, fixed here; the wait with no time limit, also in
`ask` before this issue, left out (follow-up proposed to the user).

not verified: nothing.

decisions needed: none.
