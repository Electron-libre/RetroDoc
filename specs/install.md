---
id: INS
status: accepted
adrs: [0059]
---

# Install of a released binary

## Intent

Let someone try RetroDoc without a Rust toolchain: one command fetches the `retrodoc` binary a release published for
their platform, checks it against its published SHA-256 and puts it on their machine.

## Requirements

### Behaviour

- **INS-1** (deterministic) Run with no option on a supported platform, `install.sh` must install the `retrodoc` of
  the latest release into `~/.local/bin` and print the path it wrote and the version of the installed binary.
- **INS-2** (deterministic) With `RETRODOC_VERSION` set to a release tag (`v0.15.0`), `install.sh` must install the
  binary of that release instead of the latest one.
- **INS-3** (deterministic) With `RETRODOC_INSTALL_DIR` set, `install.sh` must install the binary into that directory
  instead of `~/.local/bin`, creating it when it does not exist.
- **INS-4** (deterministic) When the install directory is not on the `PATH`, `install.sh` must print a line that tells
  the user to add it.

### Contract

- **INS-5** (deterministic) `install.sh` must map the platform `uname -s` and `uname -m` report to the release target
  of the table below.

  | `uname -s` | `uname -m` | target |
  |---|---|---|
  | `Linux` | `x86_64` | `x86_64-unknown-linux-musl` |
  | `Linux` | `aarch64`, `arm64` | `aarch64-unknown-linux-musl` |
  | `Darwin` | `arm64` | `aarch64-apple-darwin` |

- **INS-6** (deterministic) On a platform outside the table of INS-5, `install.sh` must exit non-zero before any
  download, naming the platform and pointing to the build from source.
- **INS-7** (deterministic) `install.sh` must download the asset `retrodoc-<target>.tar.gz` and its
  `retrodoc-<target>.tar.gz.sha256` (`<hex digest>  <file name>`) from `<base>/latest/download/` for the latest
  release, or from `<base>/download/<tag>/` for `RETRODOC_VERSION`, `<base>` being `RETRODOC_RELEASE_URL` when set,
  else the releases URL of the GitHub repository.
- **INS-8** (deterministic) An archive whose SHA-256 differs from the published one must make `install.sh` exit
  non-zero naming the mismatch, with any `retrodoc` already in the install directory left unchanged.
- **INS-9** (deterministic) A failed download (missing asset, unknown tag, no network) must make `install.sh` exit
  non-zero naming the URL it could not fetch, with the install directory left unchanged.
- **INS-10** (deterministic) The archive a release publishes must hold a top directory `retrodoc-<target>/` with the
  executable `retrodoc`, `LICENSE` and `README.md`.
- **INS-11** (deterministic) `install.sh` must write only the `retrodoc` executable of the archive into the install
  directory.

## Scenarios

- **INS-H1** (happy; INS-1, INS-5, INS-7, INS-10, INS-11) Given a Linux x86_64 machine with `curl` and no Rust, when the user
  runs `curl -fsSL <raw url of install.sh> | sh`, then `~/.local/bin/retrodoc` is the binary of the latest release and
  the script prints its path and `retrodoc <version>`.
- **INS-H2** (happy; INS-2, INS-3, INS-7) Given `RETRODOC_VERSION=v0.15.0` and `RETRODOC_INSTALL_DIR=/opt/bin`, when
  the user runs the script, then `/opt/bin/retrodoc` is the binary of `v0.15.0`.
- (INS-4) Given `~/.local/bin` on the `PATH`, when the install succeeds, then no `PATH` hint is printed.
- (INS-5) Given `uname -m` reports `arm64` on Linux, then the target is `aarch64-unknown-linux-musl`.
- (INS-6) Given Windows (`MINGW64_NT-10.0`) or macOS on Intel (`Darwin` `x86_64`), then the script exits non-zero,
  names the platform and the build from source, and downloads nothing.
- (INS-8) Given a `retrodoc` already installed and an archive altered after its checksum was published, when the
  script runs, then it exits non-zero and the installed `retrodoc` is the one that was there before.
- (INS-9) Given `RETRODOC_VERSION=v9.9.9` with no such release, then the script exits non-zero naming the URL of the
  missing archive.

## Non-goals

- Windows and macOS on Intel: no binary is published for them; their users build from source.
- Package managers (Homebrew, `cargo binstall`, distribution packages).
- Updating or uninstalling: running the script again replaces the binary; removing it is deleting the file.
- Verifying a signature of the archive: the SHA-256 checks the download, not who published it.
