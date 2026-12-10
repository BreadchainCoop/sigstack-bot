//! Mock dstack guest agent on a Unix socket, for tests (feature `test-util`).

use crate::DstackClient;
use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server, StatusCode};
use hyperlocal::UnixServerExt;
use sha2::{Digest, Sha256};
use std::convert::Infallible;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// How the mock answers `POST /GetKey`.
#[derive(Clone, Debug)]
pub enum GetKeyBehavior {
    /// Answer with `SHA256(root || path)`: deterministic per path, like the real agent.
    Derive([u8; 32]),
    /// Answer with this exact JSON body.
    Raw(String),
    /// Answer like an agent without the method (`Service not found`).
    Missing,
    /// Fail the first `n` calls with HTTP 503, then behave like [`Self::Derive`].
    FailFirst(usize, [u8; 32]),
}

/// Mock guest agent settings.
#[derive(Clone, Debug)]
pub struct MockGuestAgentConfig {
    pub app_id: String,
    pub compose_hash: String,
    /// Answer `/Info` with HTTP 500.
    pub info_fails: bool,
    pub get_key: GetKeyBehavior,
}

impl Default for MockGuestAgentConfig {
    fn default() -> Self {
        Self {
            app_id: "app-1".into(),
            compose_hash: "hash-1".into(),
            info_fails: false,
            get_key: GetKeyBehavior::Derive([0x11; 32]),
        }
    }
}

/// Key the mock returns for `path` under [`GetKeyBehavior::Derive`].
pub fn mock_get_key(root: &[u8; 32], path: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(root);
    hasher.update(path.as_bytes());
    hasher.finalize().into()
}

/// A running mock guest agent. Stops when dropped.
pub struct MockGuestAgent {
    _dir: tempfile::TempDir,
    socket_path: String,
    requests: Arc<Mutex<Vec<(String, String)>>>,
    handle: tokio::task::JoinHandle<()>,
}

impl MockGuestAgent {
    /// Start a mock on a fresh socket in a temp dir.
    pub async fn start(config: MockGuestAgentConfig) -> Self {
        let dir = tempfile::tempdir().expect("temp dir");
        let sock = dir.path().join("dstack.sock");
        let socket_path = sock.to_string_lossy().to_string();
        let requests = Arc::new(Mutex::new(Vec::new()));

        let config = Arc::new(config);
        let log = Arc::clone(&requests);
        let get_key_calls = Arc::new(AtomicUsize::new(0));
        let make_svc = make_service_fn(move |_conn| {
            let config = Arc::clone(&config);
            let log = Arc::clone(&log);
            let calls = Arc::clone(&get_key_calls);
            async move {
                Ok::<_, Infallible>(service_fn(move |req| {
                    handle(
                        Arc::clone(&config),
                        Arc::clone(&log),
                        Arc::clone(&calls),
                        req,
                    )
                }))
            }
        });
        let server = Server::bind_unix(&sock)
            .expect("bind mock socket")
            .serve(make_svc);
        let handle = tokio::spawn(async move {
            let _ = server.await;
        });

        for _ in 0..50 {
            if sock.exists() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }

        Self {
            _dir: dir,
            socket_path,
            requests,
            handle,
        }
    }

    pub fn socket_path(&self) -> &str {
        &self.socket_path
    }

    pub fn client(&self) -> DstackClient {
        DstackClient::new(&self.socket_path)
    }

    /// `(path, body)` of every request received so far.
    pub fn requests(&self) -> Vec<(String, String)> {
        self.requests.lock().unwrap().clone()
    }
}

impl Drop for MockGuestAgent {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

async fn handle(
    config: Arc<MockGuestAgentConfig>,
    log: Arc<Mutex<Vec<(String, String)>>>,
    get_key_calls: Arc<AtomicUsize>,
    req: Request<Body>,
) -> Result<Response<Body>, Infallible> {
    let path = req.uri().path().to_string();
    let body = hyper::body::to_bytes(req.into_body())
        .await
        .map(|b| String::from_utf8_lossy(&b).to_string())
        .unwrap_or_default();
    log.lock().unwrap().push((path.clone(), body.clone()));

    let not_found = |method: &str| {
        Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from(format!(
                r#"{{"error":"Service not found: {method}"}}"#
            )))
            .unwrap()
    };

    let out = match path.as_str() {
        "/Info" if config.info_fails => {
            return Ok(Response::builder()
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .body(Body::from("info down"))
                .unwrap());
        }
        "/Info" => format!(
            r#"{{"app_id":"{}","compose_hash":"{}","instance_id":"inst-1"}}"#,
            config.app_id, config.compose_hash
        ),
        "/GetQuote" => r#"{"quote":"cXVvdGU=","report_data":"aabb"}"#.into(),
        "/GetRaTlsCert" => {
            use base64::{engine::general_purpose::STANDARD, Engine};
            format!(r#"{{"cert":"{}"}}"#, STANDARD.encode(b"certificate-bytes"))
        }
        "/GetKey" => {
            let call = get_key_calls.fetch_add(1, Ordering::SeqCst);
            let derived = |root: &[u8; 32]| {
                let key_path = serde_json::from_str::<serde_json::Value>(&body)
                    .ok()
                    .and_then(|v| v.get("path").and_then(|p| p.as_str()).map(String::from))
                    .unwrap_or_default();
                format!(
                    r#"{{"key":"{}","signature_chain":["aa","bb"]}}"#,
                    hex::encode(mock_get_key(root, &key_path))
                )
            };
            match &config.get_key {
                GetKeyBehavior::Derive(root) => derived(root),
                GetKeyBehavior::FailFirst(n, root) if call >= *n => derived(root),
                GetKeyBehavior::FailFirst(..) => {
                    return Ok(Response::builder()
                        .status(StatusCode::SERVICE_UNAVAILABLE)
                        .body(Body::from("starting"))
                        .unwrap());
                }
                GetKeyBehavior::Raw(raw) => raw.clone(),
                GetKeyBehavior::Missing => return Ok(not_found("GetKey")),
            }
        }
        other => return Ok(not_found(other.trim_start_matches('/'))),
    };
    Ok(Response::new(Body::from(out)))
}
