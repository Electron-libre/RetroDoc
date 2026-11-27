---
priority: low
why: 'a hang only happens after a regression, which another test would also show; a comfort of diagnosis'
---
# Make the ask page tests fail instead of hanging when a question never ends

# Goal
The ask page tests wait for a question to end (`await_ended` in `crates/retrodoc-web/tests/ask_page.rs`, called by
`ask`) with no time limit. If a question never ends (a regression of the agent loop, a change of a fake script),
`cargo test` hangs on the test with no message instead of failing. The wait must fail within a few seconds, saying
which question did not end.

# Findings
* 2026-11-27, `high` review of `issues/done/ask_page_session_test_awaits_its_first_question.md`: the `GET
  /ask/questions/<n>` of `await_ended` waits on the watch channel of the exchange with no time limit.
* Other waiting tests of the same file already bound their wait with `tokio::time::timeout(Duration::from_secs(5), ...)`.

# Approach
1. Wrap the `send` of `await_ended` in `tokio::time::timeout` (5 s, as the other tests of the file) with an
   `expect` naming the question number.

# Resources
* `crates/retrodoc-web/tests/ask_page.rs` (`await_ended`, `ask`, the tests that already use `tokio::time::timeout`).
* `docs/dev/conventions.md` (test patterns).

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-27

## Understanding
Bound the wait of `await_ended` (the `GET /ask/questions/<n>` and the read of its body) to 5 s, failing with the
question number. Test code only: no spec change, no change of behaviour of the web crate.

## Plan
1. [x] Bound the wait of `await_ended`: wrap its request and body read in `tokio::time::timeout(5 s)` with an
   `expect` naming the question; verified by the ask page tests passing, and by a throwaway run where a hanging fake
   (`FakeLlm::hanging_after(0, ..)`) makes a test fail with that message within 5 s instead of hanging. (autonomous)
2. [x] Fix of the `high` review: bound to 5 s the non-htmx `POST /ask` of
   `a_question_posted_without_htmx_is_redirected_to_the_page_that_shows_it`, the other unbounded wait for a question
   to end; verified by the same throwaway hanging fake. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: 682204b645a171e7519a361292dbddf72d1b2df1

## Summary of deliverable 1
- done: `await_ended` fails after 5 s with `question <n> did not end within 5 seconds` instead of hanging.
- red: none (test harness change, no requirement traced); a throwaway test asking through a hanging fake hung until
  killed at 60 s before the change, and failed in 5.01 s with `question 1 did not end within 5 seconds` after it.
- checks: project-check passes; deliverable size 21 lines; docs n/a (doc comment only, no doc names `await_ended`).
- Code review: no findings
- not verified: nothing.
- decisions needed: none.

## Summary of deliverable 2
- done: the non-htmx `POST /ask` of `a_question_posted_without_htmx_is_redirected_to_the_page_that_shows_it` fails
  after 5 s instead of hanging (finding 1 of the `high` review, pre-existing).
- red: none (test harness change); with a hanging fake the test hung until killed at 60 s before the change, and
  failed in 5.01 s with `the question posted without htmx did not end within 5 seconds` after it.
- `high` review nit not fixed: the 5 s limit in real time could flake on a loaded runner; kept, as the issue chose
  5 s, the limit the other waits of the file already use.
- checks: project-check passes; docs n/a (test code only).
- Code review: no findings
- not verified: nothing.
- decisions needed: none.
