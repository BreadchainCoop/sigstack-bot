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
    pub dodo: DodoConfig,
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

/// Dodo Payments (merchant of record). Env: `DODO__…`.
#[derive(Debug, Clone, Deserialize)]
pub struct DodoConfig {
    /// API key (`dodo_test_…` / `dodo_live_…`). Never log.
    #[serde(default)]
    pub api_key: String,
    /// Webhook signing secret (`whsec_…`, Standard Webhooks).
    #[serde(default)]
    pub webhook_secret: String,
    /// `test_mode` or `live_mode`; picks the API host. Defaults to test mode so a
    /// missing setting can never charge real cards.
    #[serde(default = "default_dodo_environment")]
    pub environment: String,
    /// Overrides the API host (tests). Empty uses the host for `environment`.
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

impl DodoConfig {
    /// API host for this config, without a trailing slash.
    pub fn base_url(&self) -> String {
        let base = self.api_base.trim();
        if !base.is_empty() {
            return base.trim_end_matches('/').to_string();
        }
        if self.environment.trim() == "live_mode" {
            "https://live.dodopayments.com".into()
        } else {
            "https://test.dodopayments.com".into()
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

impl Default for DodoConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            webhook_secret: String::new(),
            environment: default_dodo_environment(),
            api_base: String::new(),
            product_all_access_3: String::new(),
            product_all_access_10: String::new(),
            product_all_access_3_yearly: String::new(),
            product_all_access_10_yearly: String::new(),
            product_lifetime_3: String::new(),
            product_lifetime_10: String::new(),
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

fn default_dodo_environment() -> String {
    "test_mode".into()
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
        let dodo = DodoConfig::default();
        assert_eq!(dodo.environment, "test_mode");
        assert_eq!(dodo.base_url(), "https://test.dodopayments.com");
    }

    #[test]
    fn dodo_base_url_follows_environment_or_override() {
        let live = DodoConfig {
            environment: "live_mode".into(),
            ..DodoConfig::default()
        };
        assert_eq!(live.base_url(), "https://live.dodopayments.com");
        let custom = DodoConfig {
            api_base: "http://127.0.0.1:9/".into(),
            ..live
        };
        assert_eq!(custom.base_url(), "http://127.0.0.1:9");
    }
}
