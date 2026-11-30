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
* 2026-11-30: a clean `cargo build --release -p retrodoc-cli` with every grammar takes 91 s on 24 cores (Linux
  x86_64, glibc); the binary weighs 61 MiB, dynamically linked to libssl and libcrypto (default features of `git2`),
  zlib, brotli and zstd (through OpenSSL).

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

# Tracking

Plan: validated by Cedric Brancourt <cedric.brancourt@gmail.com> on 2026-11-30

## Understanding
A tag `v*` pushed publishes a GitHub release with static binaries (Linux x86_64 and aarch64 musl, macOS arm64) and
their SHA-256; a POSIX `install.sh` installs one in one command (spec `specs/install.md`, ADR 0059). Out of scope:
Windows, macOS Intel, Homebrew, `cargo binstall`, signatures. Means: native runners, no cross-compiling tool.

## Plan
1. [x] `git2` without default features: no OpenSSL nor libssh2 in the build, so the Linux musl build is static;
   verified by `cargo tree -i openssl-sys` finding nothing, `just check` and a musl build of `retrodoc` run with
   `ldd` reporting a static binary; makes the static target of ADR 0059 possible. (autonomous)
2. [x] `install.sh` at the root and its tests (`crates/retrodoc-cli/tests/install_script.rs`: fake releases served
   from a `file://` base, `uname` stubbed on the `PATH`); verified by those tests; makes true INS-1 to INS-9, INS-11, INS-H1,
   INS-H2. (autonomous)
3. [x] Release: `scripts/package_release.rs` (rust-script: the archive of INS-10 and its `.sha256` from a built
   binary) with `scripts/test_package_release.rs`, and `.github/workflows/release.yml`: on a tag `v*` build the three
   targets on native runners, run `retrodoc --version`, package, `gh release create` with the notes of the version's
   `CHANGELOG.md` section; `workflow_dispatch` is a dry run uploading the archives as workflow artifacts, no release;
   verified by `just test-skill-scripts` and `actionlint` when available; makes true INS-10. (autonomous)
4. [x] Docs: README install in one command (and from source), `docs/dev/commands.md` (what the tag push publishes,
   the dry run), the size and build time measured; verified by `skill:update-docs`. (autonomous)

## Decisions
- Mode: autonomous
- Base commit: c8a28e2c96416e97e123f6524518c57ddaeed4db
- Targets: Linux x86_64 and aarch64 (musl, static), macOS arm64; no macOS Intel nor Windows.
- Install: `install.sh` only, no `cargo binstall` metadata.
- The workflow is tried first by its `workflow_dispatch` dry run, once `main` is pushed (no test release).
- `repository` of `Cargo.toml` fixed to `https://github.com/Electron-libre/RetroDoc` in deliverable 2.

## Deliverable 1: git2 without OpenSSL
- done: `git2` built without its default features; `openssl-sys` and `libssh2-sys` leave the lock file.
- checks: `just check` green; `cargo tree -i openssl-sys` finds nothing; a `x86_64-unknown-linux-musl` release build
  (`LIBZ_SYS_STATIC=1`, else libz-sys links the host's dynamic zlib and the link fails) is `static-pie linked`, 60 MiB,
  55 MiB stripped, 13 MiB gzipped, 31 s on top of the glibc build; it runs `init` and `scan` on a copy of the default
  smoke repository.
- red: none (no test: a build setting, checked by `cargo tree` and `ldd`).
- not verified: the aarch64 and macOS builds (deliverable 3, on the runners).
- Code review: no findings.

## Deliverable 2: install.sh
- done: `install.sh` at the root (platform from `uname`, latest release or `RETRODOC_VERSION`, SHA-256 checked,
  atomic replace of `retrodoc`, `PATH` hint) and its tests; `repository` of `Cargo.toml` names the GitHub repository.
- checks: `just check` green (the 7 tests of `install_script.rs` included); no `shellcheck` nor `dash` on this machine,
  the CI runs the tests under the `sh` of Ubuntu (dash).
- red: INS-H1, INS-H2, INS-1, INS-2, INS-3, INS-4, INS-5, INS-6, INS-7, INS-8, INS-9, INS-11: `sh` could not open
  `install.sh` (exit 127), the 7 tests failed.
- not verified: against a real GitHub release (deliverable 3, after the push).
- Code review: 1 finding: the trap on INT and TERM removed the temp dir without exiting; fixed (`exit 130`).

## Deliverable 3: release workflow
- done: `scripts/package_release.rs` (the archive of INS-10 and its `.sha256`) with its test, and
  `.github/workflows/release.yml` (three native runners, musl-gcc and a static zlib on Linux, stripped binary,
  `retrodoc --version` and a static-link check, `gh release create` with the notes of the `CHANGELOG.md` section;
  `workflow_dispatch` uploads the archives as artifacts only); `specs/install.md` accepted, every requirement traced.
- checks: `just check` and `just test-skill-scripts` green; the YAML parses; the notes extraction prints the section of
  0.14.0 and nothing for an unknown version; no `actionlint` on this machine.
- red: INS-10: `test_package_release.rs` panicked, `package_release.rs` not found.
- not verified: the workflow itself, never run: its dry run waits for `main` pushed (decision of the plan).
- Code review: 1 finding: `file!()` would point into the cache of rust-script, so `LICENSE` and `README.md` would not
  be found; not reproduced: run from another directory with a fresh build, the script finds them (rust-script
  compiles the script at its own path, as `scripts/screenshots.rs` relies on); not changed.

## Deliverable 4: docs
- done: README installs with `install.sh` (build from source kept for other platforms), tutorial §1 without the Rust
  toolchain, `docs/dev/commands.md` (what the tag push publishes, the dry run, a local static build, size and build
  time), ADR 0059 accepted, a row of `.claude/update-docs-map.md` for the install.
- checks: `just check` green.
- red: none (docs).
- not verified: the one-line install until a first release is published (the README points to `releases/latest`).
- `high` review of the issue: 7 findings, all nits:
  - fixed: the build fails when `retrodoc --version` differs from the tag; the release step completes an existing
    release (`upload --clobber`, `edit --draft=false`) so a re-run works; `install.sh` says when `curl` is missing and
    removes its `.retrodoc.partial` on a failed copy; `docs/dev/commands.md` builds with `musl-gcc`, not the glibc
    `gcc`.
  - not fixed: the README points to a release not published yet: the first release follows the merge (the push of
    the tag is the user's), the tutorial keeps the link to the build from source; `install.sh` under Rosetta on an
    Apple silicon Mac refuses `Darwin x86_64`, as INS-6 states: a change of the spec, not of this issue.
- Code review (`low`, deliverable 4): no findings.
