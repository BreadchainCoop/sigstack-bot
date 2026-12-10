//! Dstack API types.

use serde::{Deserialize, Serialize};

/// Application information from Dstack.
#[derive(Debug, Clone, Deserialize)]
pub struct AppInfo {
    /// Unique application identifier
    pub app_id: Option<String>,

    /// Hash of docker-compose configuration
    pub compose_hash: Option<String>,

    /// Unique instance identifier
    pub instance_id: Option<String>,

    /// Additional fields
    #[serde(flatten)]
    pub extra: serde_json::Value,
}

/// TDX attestation quote.
#[derive(Debug, Clone, Deserialize)]
pub struct Quote {
    /// Base64-encoded TDX quote
    pub quote: String,

    /// Report data that was included
    pub report_data: Option<String>,
}

/// `GetKey` request (dstack guest agent 0.5 `DstackGuest` API).
#[derive(Debug, Clone, Serialize)]
pub struct GetKeyRequest {
    /// Derivation path: the only input besides the app root key.
    pub path: String,
    /// Goes into the signature chain only; does not change the key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
}

/// `GetKey` response.
#[derive(Debug, Clone, Deserialize)]
pub struct GetKeyResponse {
    /// Hex-encoded 32-byte derived secret (secp256k1 private scalar by default).
    pub key: String,
    /// App root key and KMS signatures proving the key came from a genuine TEE.
    #[serde(default)]
    pub signature_chain: Vec<String>,
}

/// RA-TLS certificate response.
#[derive(Debug, Clone, Deserialize)]
pub struct RaTlsCert {
    /// Base64-encoded certificate
    pub cert: String,
}
