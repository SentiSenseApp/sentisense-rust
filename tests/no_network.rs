//! The suite does not reach the network.
//!
//! Two halves: at run time, the shared fake transport refuses any request it has no scripted
//! answer for and records it; and a scan of the test sources checks that no test builds a
//! client any other way than through `common::client`, which always installs the fake, and
//! that no test file names a network API directly.
//!
//! The scan is a source check, not process isolation: it catches the usual ways to open a
//! connection from a test file, not every conceivable one. The default transport itself is
//! tested in `src/transport.rs`, against servers on 127.0.0.1 only.

mod common;

use common::{client, FakeTransport, NETWORK_REFUSAL};
use sentisense::Error;

#[tokio::test]
async fn an_unscripted_call_fails_on_the_guard_and_is_recorded() {
    let fake = FakeTransport::new();
    let c = client(&fake);
    let err = c.stocks().quote("AAPL").await.unwrap_err();
    match &err {
        Error::Network {
            source: Some(source),
            ..
        } => assert!(source.to_string().contains(NETWORK_REFUSAL)),
        other => panic!("expected the network guard, got {other:?}"),
    }
    assert_eq!(
        fake.blocked(),
        vec!["https://app.sentisense.ai/api/v1/stocks/AAPL/quote".to_owned()]
    );
}

/// Every way of building a client with the real HTTP stack, which only `common/mod.rs` and
/// the examples (which are meant to call the live API) may use.
const FORBIDDEN: &[&str] = &[
    "Client::new(",
    "Client::from_env(",
    "ReqwestTransport",
    "Client::builder(",
    ".build()",
];

/// Network APIs no file under `tests/`, `common/mod.rs` included, may name.
const NETWORK: &[&str] = &[
    "reqwest::",
    "hyper::",
    "std::net",
    "tokio::net",
    "TcpStream",
    "TcpListener",
    "UdpSocket",
    "ToSocketAddrs",
];

#[test]
fn no_test_builds_a_client_with_a_real_transport() {
    let dir = format!("{}/tests", env!("CARGO_MANIFEST_DIR"));
    let mut offenders = Vec::new();
    let mut scanned = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        scanned += 1;
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).unwrap();
        for (n, line) in text.lines().enumerate() {
            // The list above names the patterns; skip this file's own definition of it, and
            // allow builders that are handed straight to the fake by `client_with`.
            if name == "no_network.rs" || line.trim_start().starts_with("//") {
                continue;
            }
            for pattern in FORBIDDEN {
                if line.contains(pattern) {
                    offenders.push(format!("{name}:{}: {}", n + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        scanned >= 4,
        "expected to scan the test files, found {scanned}"
    );
    assert!(
        offenders.is_empty(),
        "build clients with common::client so the fake transport is installed:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn no_test_file_names_a_network_api() {
    let root = format!("{}/tests", env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    let mut dirs = vec![std::path::PathBuf::from(&root)];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                files.push(path);
            }
        }
    }
    let mut offenders = Vec::new();
    for path in &files {
        if path.file_name().and_then(|n| n.to_str()) == Some("no_network.rs") {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
        for (n, line) in text.lines().enumerate() {
            for pattern in NETWORK {
                if line.contains(pattern) {
                    let shown = path.strip_prefix(&root).unwrap_or(path);
                    offenders.push(format!("{}:{}: {}", shown.display(), n + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        files.len() >= 5,
        "expected to scan the test files, found {}",
        files.len()
    );
    assert!(
        offenders.is_empty(),
        "tests answer through the fake transport, never the network:\n{}",
        offenders.join("\n")
    );
}
