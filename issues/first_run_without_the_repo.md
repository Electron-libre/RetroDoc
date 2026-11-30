---
priority: high
depends_on: [prebuilt_binaries]
why: 'the first run of a tester is the beta; a failure there ends the trial before any feedback'
---
# Make the first run work on a machine that never saw the repository

# Goal
Every run so far was made on the author's machine, with the `.env` of the repository, the saved caches and the local
setup. Expected: on a clean machine, a released binary goes from `init` to `generate` to `ui` on a public
application by following the README alone, and every mistake a newcomer makes (no key, a wrong key, a key of the
other provider, no credit left, a path that is not a Git repository) ends with a message that says what to do.

# Approach
1. Measure first: on a clean user account or container, follow the README with the released binary and note each
   friction and each unclear message.
2. Fix the messages and the README; the cases of an API error come from what the providers return (`retrodoc-llm`).
3. Check the case of a macOS machine if one is available, or say it is not checked.

# Milestone
A public beta

# Resources
* `README.md`, `docs/tutorial.md`, `crates/retrodoc-cli/src/commands/init.rs`, `docs/crates/llm.md`.

# Hints
* Use a throwaway key or the cheapest model for the end of the path; the user's go before any paid call.
* Scratch copies under `$TMPDIR`, never the saved runs.
