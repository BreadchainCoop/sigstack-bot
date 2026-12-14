//! Dstack guest agent client implementation.

use crate::error::DstackError;
use crate::types::*;
use hyper::{Body, Client, Method, Request};
use hyperlocal::{UnixClientExt, Uri};
use sha2::{Digest, Sha256};
use std::path::Path;
use tracing::{debug, instrument, warn};

/// Domain label for [`DstackClient::get_encryption_key`]. Changing it changes every key.
const ENCRYPTION_KEY_DOMAIN: &[u8] = b"dstack-client/aes-256-gcm/v1\0";

/// Client for Dstack guest agent.
#[derive(Clone, Debug)]
pub struct DstackClient {
    socket_path: String,
}

impl DstackClient {
    /// Create a new Dstack client.
    pub fn new(socket_path: impl Into<String>) -> Self {
        Self {
            socket_path: socket_path.into(),
        }
    }

    /// Check if running inside a TEE.
    pub async fn is_in_tee(&self) -> bool {
        if !Path::new(&self.socket_path).exists() {
            return false;
        }
        self.get_app_info().await.is_ok()
    }

    /// Get application information.
    #[instrument(skip(self))]
    pub async fn get_app_info(&self) -> Result<AppInfo, DstackError> {
        let response = self.request(Method::GET, "/Info", None).await?;
        let info: AppInfo = serde_json::from_slice(&response)?;
        debug!("Got app info: {:?}", info);
        Ok(info)
    }

    /// Generate TDX attestation quote.
    #[instrument(skip(self, report_data))]
    pub async fn get_quote(&self, report_data: &[u8]) -> Result<Quote, DstackError> {
        // Pad or truncate report_data to 64 bytes
        let mut data = [0u8; 64];
        let len = report_data.len().min(64);
        data[..len].copy_from_slice(&report_data[..len]);

        let hex_data = hex::encode(data);
        let path = format!("/GetQuote?report_data={}", hex_data);

        let response = self.request(Method::GET, &path, None).await?;
        let quote: Quote = serde_json::from_slice(&response)?;

        debug!("Generated quote with {} bytes", quote.quote.len());
        Ok(quote)
    }

    /// Deterministic 32-byte secret from the app's KMS root key (`POST /GetKey`).
    ///
    /// dstack derives it as HKDF-SHA256 over the app root key with `path` as info. It depends
    /// only on the app (its KMS-issued root key) and `path`, so it survives restarts and
    /// in-place compose upgrades, and only code running in this app's TEE can obtain it.
    /// (The old Tappd `DeriveKey` method does not exist on the dstack 0.5 socket.)
    #[instrument(skip(self))]
    pub async fn get_key(
        &self,
        path: &str,
        purpose: Option<&str>,
    ) -> Result<[u8; 32], DstackError> {
        let request = GetKeyRequest {
            path: path.to_string(),
            purpose: purpose.map(String::from),
        };

        let body = serde_json::to_vec(&request)?;
        let response = self.request(Method::POST, "/GetKey", Some(body)).await?;
        let result: GetKeyResponse = serde_json::from_slice(&response)?;

        let hex_key = result.key.strip_prefix("0x").unwrap_or(&result.key);
        let bytes = hex::decode(hex_key).map_err(|e| DstackError::KeyDerivation(e.to_string()))?;
        <[u8; 32]>::try_from(bytes.as_slice()).map_err(|_| {
            DstackError::KeyDerivation(format!(
                "GetKey returned {} bytes, expected 32",
                bytes.len()
            ))
        })
    }

    /// 32-byte symmetric key for at-rest encryption, bound to this app's TEE.
    ///
    /// SHA-256 over a fixed domain label and the [`Self::get_key`] secret for `path`, so it
    /// never equals the raw (signing) key that `GetKey` returns for the same path.
    pub async fn get_encryption_key(&self, path: &str) -> Result<[u8; 32], DstackError> {
        let secret = self.get_key(path, None).await?;
        let mut hasher = Sha256::new();
        hasher.update(ENCRYPTION_KEY_DOMAIN);
        hasher.update(secret);
        Ok(hasher.finalize().into())
    }

    /// Get RA-TLS certificate.
    #[instrument(skip(self))]
    pub async fn get_ra_tls_cert(&self) -> Result<Vec<u8>, DstackError> {
        let response = self.request(Method::GET, "/GetRaTlsCert", None).await?;
        let cert: RaTlsCert = serde_json::from_slice(&response)?;

        use base64::{engine::general_purpose::STANDARD, Engine};
        STANDARD
            .decode(&cert.cert)
            .map_err(|e| DstackError::QuoteGeneration(e.to_string()))
    }

    /// Make HTTP request to Dstack socket.
    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, DstackError> {
        if !Path::new(&self.socket_path).exists() {
            return Err(DstackError::SocketNotFound(self.socket_path.clone()));
        }

        let client = Client::unix();
        let uri = Uri::new(&self.socket_path, path);

        let body = match body {
            Some(b) => Body::from(b),
            None => Body::empty(),
        };

        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("Content-Type", "application/json")
            .body(body)
            .map_err(|e| DstackError::QuoteGeneration(format!("Failed to build request: {}", e)))?;

        let response = client.request(request).await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = hyper::body::to_bytes(response.into_body()).await?;
            let msg = String::from_utf8_lossy(&body);
            warn!("Dstack request failed: {} - {}", status, msg);
            return Err(DstackError::QuoteGeneration(format!(
                "HTTP {}: {}",
                status, msg
            )));
        }

        let body = hyper::body::to_bytes(response.into_body()).await?;
        Ok(body.to_vec())
    }
}
