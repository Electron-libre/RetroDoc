//! `retrodoc ui` as a user runs it: the real binary, asked over a socket.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use retrodoc_core::artifacts::{DomainCluster, DomainMap};
use retrodoc_core::config::Config;
use retrodoc_core::model::Feature;

fn generated_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    Config::write_default(dir.path(), false).unwrap();
    let feature = Feature {
        back_office: false,
        technical: false,
        slug: "pay-invoice".into(),
        domain_slug: "billing".into(),
        name: "Pay an invoice".into(),
        description: "Settle what is due".into(),
        source_paths: vec![],
        entry_points: Vec::new(),
        confidence: None,
    };
    retrodoc_core::artifacts::save_features(dir.path(), &[feature]).unwrap();
    DomainMap {
        domains: vec![DomainCluster {
            slug: "billing".into(),
            name: "Billing".into(),
            description: "Invoices and payments".into(),
            ..DomainCluster::default()
        }],
    }
    .save(dir.path())
    .unwrap();
    dir
}

/// Kills the server when the test ends, passed or failed.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts `retrodoc ui` on `bind` and waits for the URL it prints.
fn start(repo: &tempfile::TempDir, bind: &str) -> (Server, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_retrodoc"))
        .args(["ui", "--bind", bind, "--path"])
        .arg(repo.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let server = Server(child);
    let (lines, received) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if lines.send(line).is_err() {
                break;
            }
        }
    });
    loop {
        let line = received
            .recv_timeout(Duration::from_secs(30))
            .expect("no URL printed");
        if let Some(at) = line.find("http://") {
            let url = line[at..].split_whitespace().next().unwrap().to_string();
            return (server, url);
        }
    }
}

/// The status line and body of `GET /` at `url` (`http://host:port/`).
fn get_home(url: &str) -> (String, String) {
    get(url, "/")
}

/// The status line and body of `GET <path>` at `url` (`http://host:port/`).
fn get(url: &str, path: &str) -> (String, String) {
    let host = url
        .strip_prefix("http://")
        .unwrap()
        .trim_end_matches('/')
        .to_string();
    let mut stream = TcpStream::connect(&host).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    (head.lines().next().unwrap().to_string(), body.to_string())
}

// spec: WEB-2, WEB-3
#[test]
fn the_server_listens_on_the_address_given_and_prints_its_url() {
    let repo = generated_repo();
    let (_server, url) = start(&repo, "127.0.0.1:0");
    assert!(url.starts_with("http://127.0.0.1:"), "{url}");
    assert!(url.ends_with('/'), "{url}");
    assert!(!url.ends_with(":0/"), "the port picked is printed: {url}");
    let (status, body) = get_home(&url);
    assert_eq!(status, "HTTP/1.1 200 OK");
    assert!(body.contains("Invoices and payments"), "{body}");
}

// spec: WEB-H1
#[test]
fn the_url_printed_opens_the_frame_of_the_application_and_its_tree() {
    let repo = generated_repo();
    let name = repo
        .path()
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let (_server, url) = start(&repo, "127.0.0.1:0");
    let (status, page) = get_home(&url);
    assert_eq!(status, "HTTP/1.1 200 OK");
    let header = &page[page.find("<header").expect(&page)..page.find("</header>").expect(&page)];
    assert!(header.contains(&name), "{header}");
    for group in ["Read", "Look up", "Audit"] {
        assert!(header.contains(&format!(">{group}<")), "{group}: {header}");
    }
    assert!(page.contains(&format!(" · {name}</title>")), "{page}");
    let tree = &page[page.find("<nav class=\"tree\"").expect(&page)..];
    let tree = &tree[..tree.find("</nav>").unwrap()];
    for link in [
        "href=\"/domains/billing\"",
        "href=\"/domains/billing/pay-invoice\"",
    ] {
        assert!(tree.contains(link), "{link}: {tree}");
    }
}

// spec: WHM-9
#[test]
fn a_repository_never_initialized_asks_for_init() {
    let dir = tempfile::tempdir().unwrap();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir.path())
        .status()
        .unwrap()
        .success());
    let output = Command::new(env!("CARGO_BIN_EXE_retrodoc"))
        .args(["ui", "--bind", "127.0.0.1:0", "--path"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("retrodoc init"), "{text}");
}

// spec: SED-27, SED-29
#[test]
fn an_edit_saved_while_the_server_runs_shows_at_the_next_request() {
    let repo = generated_repo();
    let (_server, url) = start(&repo, "127.0.0.1:0");
    let page = |path: &str| get(&url, path).1;
    assert!(page("/domains/billing/pay-invoice").contains("Pay an invoice"));

    std::fs::write(
        repo.path().join(".retrodoc/edits.json"),
        r#"{"version":1,"edits":[{"kind":"feature","id":"pay-invoice","name":"Settle a bill",
            "author":null,"edited_at":"2026-11-05T10:00:00Z","fingerprint":"f"}]}"#,
    )
    .unwrap();

    let edited = page("/domains/billing/pay-invoice");
    assert!(edited.contains("<h1>Settle a bill</h1>"), "{edited}");
    // The fingerprint `f` makes the edit outdated: the generated name shows in its block only.
    let block = &edited[edited.find("<section class=\"edit\"").unwrap()..];
    let shown = edited.replace(&block[..block.find("</section>").unwrap()], "");
    assert!(!shown.contains("Pay an invoice"), "{edited}");
    let found = page("/search?q=bill");
    assert!(found.contains("Settle a bill"), "{found}");

    std::fs::write(repo.path().join(".retrodoc/edits.json"), "{ not json").unwrap();
    let generated = page("/domains/billing/pay-invoice");
    assert!(generated.contains("Pay an invoice"), "{generated}");
}
