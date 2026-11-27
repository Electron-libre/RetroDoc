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
