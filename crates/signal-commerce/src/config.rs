//! Configuration for the commerce sidecar.

use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub dstack: DstackConfig,
    #[serde(default)]
    pub entitlements: EntitlementsConfig,
    #[serde(default)]
    pub creem: CreemConfig,
    #[serde(default)]
    pub site: SiteConfig,
    #[serde(default)]
    pub log: LogConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_listen_addr")]
    pub listen_addr: String,
    #[serde(default = "default_port")]
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DstackConfig {
    #[serde(default = "default_dstack_socket")]
    pub socket_path: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EntitlementsConfig {
    #[serde(default = "default_true")]
    pub persist: bool,
    #[serde(default = "default_entitlements_path")]
    pub storage_path: PathBuf,
    #[serde(default)]
    pub legacy_compose_hash: String,
}

/// Creem (merchant of record). Env: `CREEM__…`.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct CreemConfig {
    /// API key (`creem_test_…` in test mode, `creem_…` live). Never log.
    #[serde(default)]
    pub api_key: String,
    /// Webhook signing secret from the Creem dashboard (Developers → Webhooks).
    #[serde(default)]
    pub webhook_secret: String,
    /// Overrides the API host (tests). Empty picks it from the key.
    #[serde(default)]
    pub api_base: String,
    #[serde(default)]
    pub product_all_access_3: String,
    #[serde(default)]
    pub product_all_access_10: String,
    #[serde(default)]
    pub product_all_access_3_yearly: String,
    #[serde(default)]
    pub product_all_access_10_yearly: String,
    /// Limited lifetime offer (one-time product). Leave empty to close the offer.
    #[serde(default)]
    pub product_lifetime_3: String,
    /// Limited lifetime offer (one-time product). Leave empty to close the offer.
    #[serde(default)]
    pub product_lifetime_10: String,
}

impl CreemConfig {
    /// True for a test-mode key. Test and live keys only work on their own host.
    pub fn is_test_mode(&self) -> bool {
        self.api_key.trim().starts_with("creem_test_")
    }

    /// API base including `/v1`, without a trailing slash. Test keys use the
    /// test host, so a test key can never charge real cards.
    pub fn base_url(&self) -> String {
        let base = self.api_base.trim();
        if !base.is_empty() {
            return base.trim_end_matches('/').to_string();
        }
        if self.is_test_mode() {
            "https://test-api.creem.io/v1".into()
        } else {
            "https://api.creem.io/v1".into()
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct SiteConfig {
    /// Public Pages origin + base path, no trailing slash.
    /// Example: `https://breadchaincoop.github.io/sigstack-bot/sigstack`
    #[serde(default = "default_site_public_base")]
    pub public_base_url: String,
    /// Allowed CORS origin for checkout create (Pages origin).
    #[serde(default = "default_cors_origin")]
    pub cors_origin: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LogConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen_addr: default_listen_addr(),
            port: default_port(),
        }
    }
}

impl Default for DstackConfig {
    fn default() -> Self {
        Self {
            socket_path: default_dstack_socket(),
        }
    }
}

impl Default for EntitlementsConfig {
    fn default() -> Self {
        Self {
            persist: true,
            storage_path: default_entitlements_path(),
            legacy_compose_hash: String::new(),
        }
    }
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            public_base_url: default_site_public_base(),
            cors_origin: default_cors_origin(),
        }
    }
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
        }
    }
}

fn default_listen_addr() -> String {
    "0.0.0.0".into()
}

fn default_port() -> u16 {
    8082
}

fn default_dstack_socket() -> String {
    "/var/run/dstack.sock".into()
}

fn default_true() -> bool {
    true
}

fn default_entitlements_path() -> PathBuf {
    PathBuf::from("/data/entitlements.enc")
}

fn default_site_public_base() -> String {
    "https://breadchaincoop.github.io/sigstack-bot/sigstack".into()
}

fn default_cors_origin() -> String {
    "https://breadchaincoop.github.io".into()
}

fn default_log_level() -> String {
    "info".into()
}

impl Config {
    pub fn load() -> Result<Self> {
        dotenvy::dotenv().ok();
        let config = config::Config::builder()
            .add_source(
                config::Environment::default()
                    .separator("__")
                    .try_parsing(false),
            )
            .build()
            .context("Failed to build configuration")?;
        config
            .try_deserialize()
            .context("Failed to deserialize configuration")
    }

    pub fn legacy_compose_hashes(&self) -> Vec<String> {
        self.entitlements
            .legacy_compose_hash
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let s = ServerConfig::default();
        assert_eq!(s.port, 8082);
        let creem = CreemConfig::default();
        assert!(!creem.is_test_mode());
        assert_eq!(creem.base_url(), "https://api.creem.io/v1");
    }

    #[test]
    fn creem_base_url_follows_the_key_or_override() {
        let test = CreemConfig {
            api_key: "creem_test_abc".into(),
            ..CreemConfig::default()
        };
        assert!(test.is_test_mode());
        assert_eq!(test.base_url(), "https://test-api.creem.io/v1");
        let live = CreemConfig {
            api_key: "creem_abc".into(),
            ..CreemConfig::default()
        };
        assert_eq!(live.base_url(), "https://api.creem.io/v1");
        let custom = CreemConfig {
            api_base: "http://127.0.0.1:9/v1/".into(),
            ..test
        };
        assert_eq!(custom.base_url(), "http://127.0.0.1:9/v1");
    }
}
