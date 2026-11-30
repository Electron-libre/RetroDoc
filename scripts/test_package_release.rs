#!/usr/bin/env rust-script
//! Behavior test for `package_release.rs`: the archive of a fake binary holds the layout `install.sh` reads, and its
//! `.sha256` matches it. Usage: `just test-skill-scripts`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

// spec: INS-10
fn main() {
    let dir = Path::new(file!()).parent().unwrap();
    let script = fs::canonicalize(dir.join("package_release.rs")).unwrap();
    let tmp = std::env::temp_dir().join(format!("package-release-test-{}", std::process::id()));
    let out = tmp.join("out");
    fs::create_dir_all(&out).unwrap();
    let binary = tmp.join("retrodoc");
    fs::write(&binary, "#!/bin/sh\necho 'retrodoc 0.15.0'\n").unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o644)).unwrap();

    let run = Command::new("rust-script")
        .arg(&script)
        .arg(&binary)
        .arg("aarch64-apple-darwin")
        .arg(&out)
        .output()
        .expect("rust-script must be installed");
    assert!(run.status.success(), "package failed: {}", String::from_utf8_lossy(&run.stderr));

    let asset = "retrodoc-aarch64-apple-darwin.tar.gz";
    let mut produced: Vec<String> =
        fs::read_dir(&out).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    produced.sort();
    assert_eq!(produced, [asset.to_string(), format!("{asset}.sha256")], "staging left behind?");

    // The checksum file reads as `sha256sum -c` reads it.
    let check = Command::new("sha256sum").args(["-c", &format!("{asset}.sha256")]).current_dir(&out).output().unwrap();
    assert!(check.status.success(), "checksum: {}", String::from_utf8_lossy(&check.stdout));

    // Only the top directory, with the executable, the license and the readme.
    let list = Command::new("tar").arg("-tzf").arg(out.join(asset)).output().unwrap();
    let mut entries: Vec<String> =
        String::from_utf8_lossy(&list.stdout).lines().map(|l| l.trim_end_matches('/').to_string()).collect();
    entries.sort();
    let top = "retrodoc-aarch64-apple-darwin";
    assert_eq!(
        entries,
        [top.to_string(), format!("{top}/LICENSE"), format!("{top}/README.md"), format!("{top}/retrodoc")]
    );
    let unpacked = tmp.join("unpacked");
    fs::create_dir_all(&unpacked).unwrap();
    assert!(Command::new("tar").arg("-xzf").arg(out.join(asset)).arg("-C").arg(&unpacked).status().unwrap().success());
    let mode = fs::metadata(unpacked.join(top).join("retrodoc")).unwrap().permissions().mode();
    assert_eq!(mode & 0o111, 0o111, "retrodoc is not executable: {mode:o}");

    fs::remove_dir_all(&tmp).unwrap();
    println!("ok package_release");
}
