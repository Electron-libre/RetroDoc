//! `install.sh` at the root of the repository (spec `install.md`), run by `sh` against fake releases: the archives
//! are served from a `file://` base (`RETRODOC_RELEASE_URL`), `uname` is a stub on the `PATH`, `HOME` a temp dir.
//! The fake `retrodoc` is a shell script printing its version, so no release has to be built.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../install.sh");
const LINUX_X86: &str = "x86_64-unknown-linux-musl";

/// A temp dir holding the fake releases (`releases/`), the stubs (`stub/`) and the home of the user (`home/`).
struct Sandbox {
    root: tempfile::TempDir,
}

impl Sandbox {
    fn new(os: &str, arch: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let stub = root.path().join("stub");
        fs::create_dir_all(&stub).unwrap();
        executable(
            &stub.join("uname"),
            &format!("#!/bin/sh\ncase \"$1\" in -s) echo {os} ;; -m) echo {arch} ;; *) echo {os} ;; esac\n"),
        );
        fs::create_dir_all(root.path().join("home")).unwrap();
        Self { root }
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn releases(&self) -> PathBuf {
        self.root.path().join("releases")
    }

    /// Publishes the archive of `version` for `target` under `<releases>/<dir>/`, with its `.sha256`, laid out as
    /// INS-10 says.
    fn publish(&self, dir: &str, target: &str, version: &str) {
        let work = self.root.path().join("work").join(dir.replace('/', "_"));
        let top = work.join(format!("retrodoc-{target}"));
        fs::create_dir_all(&top).unwrap();
        executable(
            &top.join("retrodoc"),
            &format!("#!/bin/sh\necho 'retrodoc {version}'\n"),
        );
        fs::write(top.join("LICENSE"), "MIT").unwrap();
        fs::write(top.join("README.md"), "# RetroDoc").unwrap();
        let out = self.releases().join(dir);
        fs::create_dir_all(&out).unwrap();
        let asset = format!("retrodoc-{target}.tar.gz");
        let status = Command::new("tar")
            .arg("-czf")
            .arg(out.join(&asset))
            .arg("-C")
            .arg(&work)
            .arg(format!("retrodoc-{target}"))
            .status()
            .unwrap();
        assert!(status.success());
        let digest = Command::new("sha256sum")
            .arg(&asset)
            .current_dir(&out)
            .output()
            .unwrap();
        assert!(digest.status.success());
        fs::write(out.join(format!("{asset}.sha256")), digest.stdout).unwrap();
    }

    fn latest(&self, target: &str, version: &str) {
        self.publish("latest/download", target, version);
    }

    /// Runs `sh install.sh` with `envs` added, the stubs first on a `PATH` that holds `path_extra` too.
    fn install(&self, envs: &[(&str, &str)], path_extra: &str) -> Output {
        let path = format!(
            "{}:{path_extra}/usr/local/bin:/usr/bin:/bin",
            self.root.path().join("stub").display()
        );
        let mut cmd = Command::new("sh");
        cmd.arg(SCRIPT)
            .env_clear()
            .env("PATH", path)
            .env("HOME", self.home())
            .env(
                "RETRODOC_RELEASE_URL",
                format!("file://{}", self.releases().display()),
            );
        for (key, value) in envs {
            cmd.env(key, value);
        }
        cmd.output().unwrap()
    }
}

fn executable(path: &Path, body: &str) {
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn installed_version(bin: &Path) -> String {
    let out = Command::new(bin).arg("--version").output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// spec: INS-H1, INS-1, INS-11
#[test]
fn installs_the_latest_release_into_the_local_bin_of_the_user() {
    let sandbox = Sandbox::new("Linux", "x86_64");
    sandbox.latest(LINUX_X86, "0.15.0");

    let out = sandbox.install(&[], "");

    assert!(out.status.success(), "{}", stderr(&out));
    let bin_dir = sandbox.home().join(".local/bin");
    let bin = bin_dir.join("retrodoc");
    assert_eq!(installed_version(&bin), "retrodoc 0.15.0");
    let printed = stdout(&out);
    assert!(printed.contains(&bin.display().to_string()), "{printed}");
    assert!(printed.contains("retrodoc 0.15.0"), "{printed}");
    let names: Vec<_> = fs::read_dir(&bin_dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(names, ["retrodoc"], "only the executable is installed");
}

// spec: INS-H2, INS-2, INS-3
#[test]
fn installs_the_release_of_the_tag_asked_into_the_directory_asked() {
    let sandbox = Sandbox::new("Linux", "x86_64");
    sandbox.latest(LINUX_X86, "0.16.0");
    sandbox.publish("download/v0.15.0", LINUX_X86, "0.15.0");
    let dir = sandbox.root.path().join("opt/bin");

    let out = sandbox.install(
        &[
            ("RETRODOC_VERSION", "v0.15.0"),
            ("RETRODOC_INSTALL_DIR", dir.to_str().unwrap()),
        ],
        "",
    );

    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(installed_version(&dir.join("retrodoc")), "retrodoc 0.15.0");
    assert!(!sandbox.home().join(".local/bin/retrodoc").exists());
}

// spec: INS-4
#[test]
fn tells_to_add_the_install_directory_to_the_path_only_when_it_is_missing() {
    let sandbox = Sandbox::new("Linux", "x86_64");
    sandbox.latest(LINUX_X86, "0.15.0");
    let bin_dir = sandbox.home().join(".local/bin");

    let missing = sandbox.install(&[], "");
    let present = sandbox.install(&[], &format!("{}:", bin_dir.display()));

    assert!(missing.status.success() && present.status.success());
    assert!(stdout(&missing).contains("PATH"), "{}", stdout(&missing));
    assert!(!stdout(&present).contains("PATH"), "{}", stdout(&present));
}

// spec: INS-5, INS-7
#[test]
fn maps_each_supported_platform_to_its_release_target() {
    for (os, arch, target) in [
        ("Linux", "x86_64", "x86_64-unknown-linux-musl"),
        ("Linux", "aarch64", "aarch64-unknown-linux-musl"),
        ("Linux", "arm64", "aarch64-unknown-linux-musl"),
        ("Darwin", "arm64", "aarch64-apple-darwin"),
    ] {
        let sandbox = Sandbox::new(os, arch);
        sandbox.latest(target, "0.15.0");

        let out = sandbox.install(&[], "");

        assert!(out.status.success(), "{os} {arch}: {}", stderr(&out));
        assert!(sandbox.home().join(".local/bin/retrodoc").exists());
    }
}

// spec: INS-6
#[test]
fn refuses_a_platform_with_no_release_before_any_download() {
    for (os, arch) in [("Darwin", "x86_64"), ("MINGW64_NT-10.0", "x86_64")] {
        let sandbox = Sandbox::new(os, arch);
        // A release for every target: a download would succeed if one were tried.
        for target in [
            LINUX_X86,
            "aarch64-unknown-linux-musl",
            "aarch64-apple-darwin",
            "x86_64-apple-darwin",
        ] {
            sandbox.latest(target, "0.15.0");
        }

        let out = sandbox.install(&[], "");

        assert!(!out.status.success());
        let err = stderr(&out);
        assert!(err.contains(os) && err.contains(arch), "{err}");
        assert!(err.contains("source"), "{err}");
        assert!(!sandbox.home().join(".local/bin").exists());
    }
}

// spec: INS-8
#[test]
fn refuses_an_archive_that_does_not_match_its_checksum() {
    let sandbox = Sandbox::new("Linux", "x86_64");
    sandbox.latest(LINUX_X86, "0.15.0");
    let bin_dir = sandbox.home().join(".local/bin");
    fs::create_dir_all(&bin_dir).unwrap();
    executable(
        &bin_dir.join("retrodoc"),
        "#!/bin/sh\necho 'retrodoc 0.14.0'\n",
    );
    let asset = sandbox
        .releases()
        .join(format!("latest/download/retrodoc-{LINUX_X86}.tar.gz"));
    let mut bytes = fs::read(&asset).unwrap();
    bytes.extend_from_slice(b"altered");
    fs::write(&asset, bytes).unwrap();

    let out = sandbox.install(&[], "");

    assert!(!out.status.success());
    assert!(stderr(&out).contains("SHA-256"), "{}", stderr(&out));
    assert_eq!(
        installed_version(&bin_dir.join("retrodoc")),
        "retrodoc 0.14.0"
    );
}

// spec: INS-9
#[test]
fn names_the_url_it_could_not_fetch() {
    let sandbox = Sandbox::new("Linux", "x86_64");
    sandbox.latest(LINUX_X86, "0.15.0");

    let out = sandbox.install(&[("RETRODOC_VERSION", "v9.9.9")], "");

    assert!(!out.status.success());
    let err = stderr(&out);
    assert!(
        err.contains(&format!("download/v9.9.9/retrodoc-{LINUX_X86}.tar.gz")),
        "{err}"
    );
    assert!(!sandbox.home().join(".local/bin").exists());
}
