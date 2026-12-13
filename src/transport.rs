//! The HTTP layer, behind a small trait.
//!
//! The client builds each request, applies the timeout, and owns the retry rules; a
//! [`Transport`] only sends one request and reads the whole response. The default is
//! [`ReqwestTransport`]. Supply your own with
//! [`ClientBuilder::transport`](crate::ClientBuilder::transport) to route calls through
//! another HTTP stack or a test double.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use crate::error::BoxError;

/// The HTTP method of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HttpMethod {
    /// `GET`.
    Get,
    /// `POST`.
    Post,
}

impl HttpMethod {
    /// The method name, `"GET"` or `"POST"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            HttpMethod::Get => "GET",
            HttpMethod::Post => "POST",
        }
    }
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One request, fully built: absolute URL with its query string, headers and body.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct HttpRequest {
    /// The method.
    pub method: HttpMethod,
    /// The absolute URL, query string included.
    pub url: String,
    /// Header names and values, in the order they are sent.
    pub headers: Vec<(String, String)>,
    /// The JSON body of a `POST`.
    pub body: Option<Vec<u8>>,
}

impl HttpRequest {
    /// The first header with this name, compared case-insensitively.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

impl fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Never print the API key.
        let headers: Vec<(&str, &str)> = self
            .headers
            .iter()
            .map(|(k, v)| {
                if k.eq_ignore_ascii_case(crate::client::API_KEY_HEADER) {
                    (k.as_str(), "<redacted>")
                } else {
                    (k.as_str(), v.as_str())
                }
            })
            .collect();
        f.debug_struct("HttpRequest")
            .field("method", &self.method)
            .field("url", &self.url)
            .field("headers", &headers)
            .field("body_len", &self.body.as_ref().map(Vec::len))
            .finish()
    }
}

/// One response, read in full.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct HttpResponse {
    /// The HTTP status.
    pub status: u16,
    /// Header names and values.
    pub headers: Vec<(String, String)>,
    /// The body bytes.
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// A response with this status, these headers and this body.
    pub fn new(status: u16, headers: Vec<(String, String)>, body: impl Into<Vec<u8>>) -> Self {
        HttpResponse {
            status,
            headers,
            body: body.into(),
        }
    }

    /// The first header with this name, compared case-insensitively.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// The future a [`Transport`] returns.
pub type TransportFuture<'a> =
    Pin<Box<dyn Future<Output = Result<HttpResponse, BoxError>> + Send + 'a>>;

/// Sends one HTTP request and reads the whole response.
///
/// Return `Ok` for every response that arrived, whatever its status: the client maps statuses
/// to errors and decides what to retry. Return `Err` only when no response arrived. The client
/// applies its own timeout around [`send`](Transport::send).
///
/// Do not follow redirects: return the `3xx` as it arrived. A followed redirect would carry
/// the API key header to wherever the `Location` points.
pub trait Transport: Send + Sync + 'static {
    /// Send `request` and read the full response.
    fn send(&self, request: HttpRequest) -> TransportFuture<'_>;
}

/// The default transport: `reqwest` with rustls.
///
/// Redirects are not followed, so the API key never travels to a host it was not sent to. A
/// `3xx` answer comes back as [`Error::Api`](crate::Error::Api) with its status.
#[derive(Debug, Clone)]
pub struct ReqwestTransport {
    client: reqwest::Client,
}

impl ReqwestTransport {
    /// A transport with this connect timeout.
    pub fn new(connect_timeout: Duration) -> Result<Self, BoxError> {
        let client = Self::client_builder(connect_timeout).build()?;
        Ok(ReqwestTransport { client })
    }

    fn client_builder(connect_timeout: Duration) -> reqwest::ClientBuilder {
        reqwest::Client::builder()
            // Explicit, so an application that also enables reqwest's default TLS does not
            // switch this client to it.
            .use_rustls_tls()
            .connect_timeout(connect_timeout)
            .redirect(reqwest::redirect::Policy::none())
    }
}

impl Transport for ReqwestTransport {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            let method = match request.method {
                HttpMethod::Get => reqwest::Method::GET,
                HttpMethod::Post => reqwest::Method::POST,
            };
            let mut builder = self.client.request(method, request.url.as_str());
            for (name, value) in &request.headers {
                builder = builder.header(name.as_str(), value.as_str());
            }
            if let Some(body) = request.body {
                builder = builder.body(body);
            }
            let response = builder.send().await?;
            let status = response.status().as_u16();
            let headers = response
                .headers()
                .iter()
                .filter_map(|(k, v)| {
                    v.to_str()
                        .ok()
                        .map(|v| (k.as_str().to_owned(), v.to_owned()))
                })
                .collect();
            let body = response.bytes().await?.to_vec();
            Ok(HttpResponse {
                status,
                headers,
                body,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    //! The default transport against throwaway servers on 127.0.0.1. Nothing here leaves the
    //! machine; the fake transport the other tests use cannot show what `reqwest` itself does.

    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};

    /// A loopback HTTP server that answers every connection with `response` and records each
    /// request head it read.
    fn serve(response: String) -> (u16, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind 127.0.0.1");
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let head = read_head(&mut stream);
                log.lock().unwrap().push(head);
                let _ = stream.write_all(response.as_bytes());
            }
        });
        (port, seen)
    }

    fn read_head(stream: &mut TcpStream) -> String {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 1024];
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    fn client_for(port: u16) -> crate::Client {
        // The production builder, with system proxies off so a proxy set in the environment
        // cannot answer for the loopback servers.
        let client = ReqwestTransport::client_builder(Duration::from_secs(5))
            .no_proxy()
            .build()
            .unwrap();
        crate::Client::builder()
            .api_key("ssk_redirect_probe")
            .base_url(format!("http://127.0.0.1:{port}"))
            .max_retries(0)
            .timeout(Duration::from_secs(5))
            .transport(ReqwestTransport { client })
            .build()
            .unwrap()
    }

    #[tokio::test]
    async fn redirects_are_not_followed_so_the_key_stays_with_the_api_host() {
        for status in [301u16, 302, 303, 307, 308] {
            let (elsewhere, elsewhere_seen) = serve(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 17\r\n\
                 Connection: close\r\n\r\n{\"ticker\":\"AAPL\"}"
                    .to_owned(),
            );
            let (api, api_seen) = serve(format!(
                "HTTP/1.1 {status} Moved\r\nLocation: http://127.0.0.1:{elsewhere}/collect\r\n\
                 Content-Length: 0\r\nConnection: close\r\n\r\n"
            ));

            let result = client_for(api).stocks().quote("AAPL").await;

            let api_heads = api_seen.lock().unwrap().clone();
            assert_eq!(api_heads.len(), 1, "{status}: the API host got one request");
            assert!(
                api_heads[0].contains("ssk_redirect_probe"),
                "{status}: the key went to the API host"
            );
            let followed = elsewhere_seen.lock().unwrap().clone();
            assert!(
                followed.is_empty(),
                "{status}: the redirect was followed and the other host received {followed:?}"
            );
            match result {
                Err(crate::Error::Api { status: s, .. }) => assert_eq!(s, status),
                other => panic!("{status}: expected Error::Api, got {other:?}"),
            }
        }
    }
}
