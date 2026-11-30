---
priority: high
why: 'a wide public will not install a Rust toolchain and build the workspace to try a tool'
---
# Publish prebuilt binaries at each release

# Goal
Installing RetroDoc means cloning the repository and `cargo build --release` with the pinned toolchain; the GitHub
repository has no release. Expected: each release tag publishes binaries for the common platforms on GitHub, with
their checksums, and the README installs RetroDoc in one command.

# Findings
* 2026-11-30: `gh release list` shows no release; tags exist locally and on the remote up to `v0.14.0`.
* 2026-11-30: the CI (`.github/workflows/ci.yml`, `cardinal.yml`) runs checks only; `skill:release` leaves the push
  to the user.
* 2026-11-30: the binary has never been built nor run on macOS (no record in the repository or the ledger).

# Approach
1. A workflow on a pushed tag: build `retrodoc` for Linux x86_64 and macOS arm64 at least (candidates to weigh:
   Linux aarch64, macOS x86_64, Windows), attach the archives and their SHA-256 to a GitHub release.
2. Candidates for the install, to choose at the plan: a shell install script, `cargo binstall` metadata, a Homebrew
   tap.
3. Measure the binary size and build time with every tree-sitter grammar on.

# Milestone
A public beta

# Resources
* `docs/dev/commands.md`, `.claude/skills/release/`, `.github/workflows/`, `rust-toolchain.toml`.
* `.github/install_cardinal.sh`: how Cardinal installs its own released binary, checked against its SHA-256.

# Hints
* Native dependencies (tree-sitter grammars in C, TLS) decide whether a static Linux build is possible.
