# 0059. Releases publish static binaries and an install script

Status: Proposed

## Context

Installing RetroDoc meant cloning the repository and building the workspace with the pinned Rust toolchain: a wall
for the public beta, whose testers are not Rust developers. The GitHub repository published no release. The binary
links C code (the tree-sitter grammars, libgit2) and, through the default features of `git2`, OpenSSL and libssh2,
which RetroDoc never uses: it reads local repositories only, its HTTP goes through `reqwest` with rustls.

## Decision

A workflow on each pushed tag `v*` builds `retrodoc` for `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`
(native runners, statically linked, so one binary runs on any distribution) and `aarch64-apple-darwin`, runs
`retrodoc --version` on each, and attaches to a GitHub release one `retrodoc-<target>.tar.gz` per target with its
`.sha256`. The asset names carry no version, so `releases/latest/download/` reaches the latest one without the API.
`git2` drops its default features to remove OpenSSL and libssh2 from the build. A POSIX `install.sh` at the root picks
the target from `uname`, downloads the archive, checks its SHA-256 and installs the binary (spec `install.md`).

Rejected: a Homebrew tap and `cargo binstall` metadata, each one more channel to keep in step with the release for an
audience the script already serves; `cross` or `cargo-zigbuild`, needless while native runners exist for every
target; Windows and macOS on Intel, never run by the project and with no tester asking.

## Consequences

- Pushing a release tag now publishes a GitHub release: the push stays the user's (`skill:release`).
- A platform outside the three targets builds from source, as before.
- A failure of the workflow leaves a tag with no release; the workflow is re-run on the tag.
- `git2` cannot clone or fetch over HTTPS or SSH: a feature needing it adds the features back and must keep the Linux
  build static.
