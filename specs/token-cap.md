---
id: CAP
status: accepted
adrs: [0015]
---

# Token cap

## Intent

Let the user bound the tokens a command spends, with a cap they set rather than an estimate they read, so that a
run on an application unlike the measured ones stops before it costs more than they accept, the work done kept for
the next run.

## Requirements

### Behaviour

- **CAP-1** (deterministic) `generate`, `ask`, `chat` and `ui --ask` must take a cap in tokens, from the flag
  `--token-cap <N>` or else from `token_cap` in `[llm]` of `retrodoc.toml`; with neither, no cap applies and the
  command runs as today.
- **CAP-2** (deterministic) A command under a cap must make no LLM call that would take the tokens of the command
  past the cap (CAP-6): the first call refused stops it, with an error that says the token cap stopped it and gives
  the tokens used and the cap.
- **CAP-3** (deterministic) A `generate` stopped by the cap must keep the units done, as a run that fails does
  (RER-5), so that the same command run again, with the same cap or a higher one, resumes with the units not done.
- **CAP-4** (deterministic) The error of a `generate` stopped by the cap must name the pass it stopped in and the
  passes of its estimate it did not reach, and say that `generate` run again resumes where it stopped.
- **CAP-5** (deterministic) `generate` must stop before its first LLM call when the low bound of the total tokens of
  its estimate (prompt and completion) passes the cap, with an error that gives both figures, the saved results left
  as they were (`--force` included).

### Contract

- **CAP-6** (deterministic) The tokens of a command are the prompt and completion tokens its servers reported,
  summed over every pass and model. A call must go out only when the tokens of the command, plus one reserve per call
  in flight and one for itself, stay within the cap, a reserve being the most tokens one answered call of the command
  used; until a call has answered with more than zero tokens, a call goes out only when none is in flight. A call
  that would pass the cap waits for the calls in flight and is refused only when none is left.
- **CAP-7** (deterministic) A call refused by the cap must stop, unsent, the passes that otherwise go on without an
  answer, as a refused key does (FRE-10).
- **CAP-8** (deterministic) Under a cap, an answer whose server reported no usage must stop the command at that
  answer, with an error that says the server reports no token counts so the cap cannot hold, and tells to remove the
  cap to run on this server; every call after it is refused unsent with that error.
- **CAP-9** (deterministic) `chat` stopped by the cap must end the session after printing the error of CAP-2, with
  the recap of the session.
- **CAP-10** (deterministic) A cap that is not a positive integer (`--token-cap 0`, a `token_cap` that is zero,
  negative or not an integer) must be refused before any call with an error that names it, the flag or the key.
- **CAP-11** (deterministic) The cap must count the tokens of one command only: a `generate` run again starts from
  zero, the tokens of the earlier runs not counted.
- **CAP-12** (deterministic) `ui --ask` whose cap is reached must refuse each question asked with the error of CAP-2
  on the page, and still serve the pages of the docs.

## Scenarios

- **CAP-H1** (happy; CAP-1, CAP-2, CAP-3, CAP-4) Given a repository never documented and `--token-cap 200000`, when
  `generate` reaches the cap in its `use-cases` pass, then it stops with the tokens used and the cap, names
  `use-cases` and the passes after it, and keeps the use cases done; when `generate` runs again with a higher cap,
  it asks only the use cases not done.
- **CAP-H2** (happy; CAP-1, CAP-9) Given `token_cap = 50000` in `retrodoc.toml`, when a `chat` session reaches it,
  then the session ends on the error of the cap and prints its recap.
- (CAP-1) Given `token_cap = 50000` in `retrodoc.toml` and `--token-cap 80000`, when `ask` runs, then the cap is
  80000.
- (CAP-5) Given an estimate whose total is between 300000 and 900000 tokens and `--token-cap 200000`, when
  `generate` runs, then it stops before its first call, giving 300000 and 200000; with `--token-cap 400000` it
  starts.
- (CAP-6) Given a cap of 10000, 6000 tokens used and a largest answered call of 2000 tokens, when the pass has one
  call in flight, then one more call goes out (6000 + 2000 + 2000 = 10000) and the next one waits; when the two in
  flight answer with 500 tokens each, it goes out (7000 + 2000), and with 2000 each it is refused.
- (CAP-6) Given `concurrency = 8` and a cap, when the first calls of the command go out, then one goes out alone
  and the others wait for its answer.
- (CAP-7) Given a cap reached in the sources of the brief, when the call is refused, then `generate` stops there,
  with no warning that it goes on with a guess.
- (CAP-8) Given a local server that sends no `usage` block and a cap, when its first answer comes back, then the
  command stops with the error of CAP-8, and `ui --ask` refuses each later question with it, sending nothing; with no
  cap, it runs as today.
- (CAP-6) Given a server whose first answer reports zero tokens, when the next calls are made, then they still go out
  one at a time.
- (CAP-5) Given a documented repository, when `generate --force` is refused by the cap, then the saved results are
  still there.
- (CAP-12) Given `ui --ask` whose cap was reached, when a question is asked on the page, then it is refused with the
  error of the cap and the domain pages still open.
- (CAP-10) Given `token_cap = 0`, when `generate` runs, then it stops before any call naming `token_cap`.
- (CAP-11) Given a `generate` stopped by a cap of 100000 after 95000 tokens, when it runs again with the same cap,
  then it can spend 100000 more tokens.

## Non-goals

- Pricing: the cap is in tokens, each user converting them with the prices of their plan (ADR 0015).
- A cap that no call can pass: a call larger than every one before it can take the tokens past the cap by its
  excess over the reserve; the recap shows what was used.
- Counting the tokens a server did not report, or estimating them from characters (ADR 0015).
- A cap over several commands or over the runs of a repository (a budget): each command counts its own.
- A cap on the commands other than those of CAP-1 through a flag: the key of `retrodoc.toml` reaches the commands
  that call the LLM through the same accounting, with no flag of their own.
