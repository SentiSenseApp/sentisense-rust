//! Shared test support: a scripted fake transport.
//!
//! Every test builds its client through [`client`] or [`client_with`], which always install a
//! [`FakeTransport`]. The fake answers from a script and never opens a socket; a request with
//! no scripted answer fails with "Tests may not reach the network" and is recorded, so a test
//! that forgets to script a response fails instead of calling the live API.
//! `tests/no_network.rs` checks both halves of that guard.

#![allow(dead_code)]

use std::collections::{BTreeSet, VecDeque};
use std::sync::{Arc, Mutex};

use sentisense::{
    BoxError, Client, ClientBuilder, HttpRequest, HttpResponse, Transport, TransportFuture,
};

pub const NETWORK_REFUSAL: &str = "Tests may not reach the network";

pub enum Scripted {
    Respond(HttpResponse),
    Fail(String),
    Hang,
}

#[derive(Clone, Default)]
pub struct FakeTransport {
    script: Arc<Mutex<VecDeque<Scripted>>>,
    requests: Arc<Mutex<Vec<HttpRequest>>>,
    blocked: Arc<Mutex<Vec<String>>>,
    fallback: Arc<Mutex<Option<(u16, String)>>>,
}

impl FakeTransport {
    pub fn new() -> Self {
        Self::default()
    }

    /// Queue a JSON response.
    pub fn json(&self, status: u16, body: &str) -> &Self {
        self.respond(status, &[("Content-Type", "application/json")], body)
    }

    /// Queue a response with headers.
    pub fn respond(&self, status: u16, headers: &[(&str, &str)], body: &str) -> &Self {
        let headers = headers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        self.script
            .lock()
            .unwrap()
            .push_back(Scripted::Respond(HttpResponse::new(status, headers, body)));
        self
    }

    /// Queue a transport failure (no HTTP response).
    pub fn fail(&self, message: &str) -> &Self {
        self.script
            .lock()
            .unwrap()
            .push_back(Scripted::Fail(message.to_owned()));
        self
    }

    /// Queue a request that never answers.
    pub fn hang(&self) -> &Self {
        self.script.lock().unwrap().push_back(Scripted::Hang);
        self
    }

    /// Answer every unscripted request with this status and body instead of refusing it.
    pub fn always(&self, status: u16, body: &str) -> &Self {
        *self.fallback.lock().unwrap() = Some((status, body.to_owned()));
        self
    }

    pub fn requests(&self) -> Vec<HttpRequest> {
        self.requests.lock().unwrap().clone()
    }

    pub fn last(&self) -> HttpRequest {
        self.requests()
            .last()
            .cloned()
            .expect("no request was sent")
    }

    pub fn count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    pub fn blocked(&self) -> Vec<String> {
        self.blocked.lock().unwrap().clone()
    }

    pub fn clear(&self) {
        self.requests.lock().unwrap().clear();
        self.blocked.lock().unwrap().clear();
    }
}

impl Transport for FakeTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        let url = request.url.clone();
        self.requests.lock().unwrap().push(request);
        let next = self.script.lock().unwrap().pop_front();
        let fallback = self.fallback.lock().unwrap().clone();
        let blocked = self.blocked.clone();
        Box::pin(async move {
            match next {
                Some(Scripted::Respond(r)) => Ok(r),
                Some(Scripted::Fail(m)) => Err(BoxError::from(m)),
                Some(Scripted::Hang) => {
                    std::future::pending::<()>().await;
                    unreachable!()
                }
                None => match fallback {
                    Some((status, body)) => Ok(HttpResponse::new(
                        status,
                        vec![("Content-Type".into(), "application/json".into())],
                        body,
                    )),
                    None => {
                        blocked.lock().unwrap().push(url);
                        Err(BoxError::from(NETWORK_REFUSAL))
                    }
                },
            }
        })
    }
}

pub const TEST_KEY: &str = "ssk_test";

/// A client over `fake` with a test key and no retries.
pub fn client(fake: &FakeTransport) -> Client {
    client_with(fake, |b| b.max_retries(0))
}

/// A client over `fake` with a test key, customised by `f`. The fake transport is installed
/// last, so `f` cannot replace it.
pub fn client_with(fake: &FakeTransport, f: impl FnOnce(ClientBuilder) -> ClientBuilder) -> Client {
    f(Client::builder().api_key(TEST_KEY))
        .transport(fake.clone())
        .build()
        .expect("client builds")
}

/// The path of a recorded request, without host or query.
pub fn path_of(req: &HttpRequest) -> String {
    let url = url::Url::parse(&req.url).unwrap();
    url.path().to_owned()
}

/// The decoded query pairs of a recorded request, sorted.
pub fn query_of(req: &HttpRequest) -> Vec<(String, String)> {
    let url = url::Url::parse(&req.url).unwrap();
    let mut pairs: Vec<(String, String)> = url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    pairs.sort();
    pairs
}

pub fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path}: {e}"))
}

pub fn fixture_json(name: &str) -> serde_json::Value {
    serde_json::from_str(&fixture(name)).unwrap()
}

/// Like [`client_with`], but returns the build result so a test can check a refusal.
pub fn try_client_with(
    fake: &FakeTransport,
    f: impl FnOnce(ClientBuilder) -> ClientBuilder,
) -> sentisense::Result<Client> {
    f(Client::builder()).transport(fake.clone()).build()
}

/// The keys of every `extra` map in a model's debug text.
pub fn undeclared(debug: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for (start, _) in debug.match_indices("extra: {") {
        let (mut depth, mut text, mut escaped, mut key) = (0, false, false, String::new());
        for c in debug[start + "extra: ".len()..].chars() {
            if text {
                match c {
                    _ if escaped => escaped = false,
                    '\\' => escaped = true,
                    '"' => text = false,
                    _ if depth == 1 => key.push(c),
                    _ => {}
                }
                continue;
            }
            match c {
                '"' => {
                    text = true;
                    if depth == 1 {
                        key.clear();
                    }
                }
                ':' if depth == 1 => {
                    keys.insert(key.clone());
                }
                '{' | '[' | '(' => depth += 1,
                '}' | ']' | ')' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
        }
    }
    keys
}
