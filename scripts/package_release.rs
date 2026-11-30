#!/usr/bin/env rust-script
//! The archive of a release for one target (spec `install.md`, ADR 0059), as `install.sh` reads it.
//!
//! `package_release.rs <binary> <target> <out dir>` writes `<out dir>/retrodoc-<target>.tar.gz`, whose top directory
//! `retrodoc-<target>/` holds the `retrodoc` executable, `LICENSE` and `README.md` of the repository, and its
//! `retrodoc-<target>.tar.gz.sha256` (`<hex digest>  <file name>`, as `sha256sum` prints it).
//!
//! Usage: run by `.github/workflows/release.yml` after the build of each target; needs `tar` and `sha256sum` or
//! `shasum`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [binary, target, out] = args.as_slice() else {
        eprintln!("usage: package_release.rs <binary> <target> <out dir>");
        exit(2);
    };
    let root = Path::new(file!()).parent().unwrap().join("..");
    let out = PathBuf::from(out);
    let name = format!("retrodoc-{target}");
    let staging = out.join(format!(".{name}.staging"));
    let top = staging.join(&name);
    fs::create_dir_all(&top).unwrap_or_else(|e| fail(&format!("cannot create {}: {e}", top.display())));
    copy(Path::new(binary), &top.join("retrodoc"));
    fs::set_permissions(top.join("retrodoc"), fs::Permissions::from_mode(0o755)).unwrap();
    copy(&root.join("LICENSE"), &top.join("LICENSE"));
    copy(&root.join("README.md"), &top.join("README.md"));

    let asset = format!("{name}.tar.gz");
    run(Command::new("tar")
        .arg("-czf")
        .arg(out.join(&asset))
        .arg("-C")
        .arg(&staging)
        .arg(&name));
    fs::remove_dir_all(&staging).unwrap();

    let digest = sha256(&out, &asset);
    fs::write(out.join(format!("{asset}.sha256")), format!("{digest}  {asset}\n")).unwrap();
    println!("{}", out.join(&asset).display());
}

fn copy(from: &Path, to: &Path) {
    fs::copy(from, to).unwrap_or_else(|e| fail(&format!("cannot copy {}: {e}", from.display())));
}

/// The hex SHA-256 of `dir/file`, by `sha256sum` (Linux) or `shasum -a 256` (macOS).
fn sha256(dir: &Path, file: &str) -> String {
    let out = Command::new("sha256sum")
        .arg(file)
        .current_dir(dir)
        .output()
        .or_else(|_| Command::new("shasum").args(["-a", "256", file]).current_dir(dir).output())
        .unwrap_or_else(|e| fail(&format!("neither sha256sum nor shasum runs: {e}")));
    if !out.status.success() {
        fail(&String::from_utf8_lossy(&out.stderr));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace().next().map(str::to_owned).unwrap_or_else(|| fail("no digest printed"))
}

fn run(cmd: &mut Command) {
    let status = cmd.status().unwrap_or_else(|e| fail(&format!("cannot run {cmd:?}: {e}")));
    if !status.success() {
        fail(&format!("{cmd:?} failed: {status}"));
    }
}

fn fail(message: &str) -> ! {
    eprintln!("package_release: {message}");
    exit(1);
}
