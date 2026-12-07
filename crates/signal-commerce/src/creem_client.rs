//! Minimal Creem client (reqwest): checkout creation only.
//!
//! Creem is the merchant of record. One `POST /v1/checkouts` call covers both
//! subscription products (monthly, yearly) and one-time products (the limited
//! lifetime offer); the product itself decides which it is.

use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::config::CreemConfig;

pub const PENDING_TTL_HOURS: i64 = 48;
pub const PAST_DUE_GRACE_DAYS: i64 = 7;

#[derive(Clone)]
pub struct CreemClient {
    http: Client,
    api_key: String,
    api_base: String,
}

#[derive(Debug, Deserialize)]
pub struct Checkout {
    pub id: String,
    pub checkout_url: Option<String>,
}

impl CreemClient {
    pub fn new(cfg: &CreemConfig) -> Self {
        Self {
            http: Client::new(),
            api_key: cfg.api_key.clone(),
            api_base: cfg.base_url(),
        }
    }

    pub async fn create_checkout(
        &self,
        product_id: &str,
        plan_sku: &str,
        link_token: &str,
        success_url: &str,
    ) -> Result<Checkout> {
        if self.api_key.trim().is_empty() {
            return Err(anyhow!("CREEM__API_KEY is not configured"));
        }
        let res = self
            .http
            .post(format!("{}/checkouts", self.api_base))
            .header("x-api-key", &self.api_key)
            .json(&checkout_body(
                product_id,
                plan_sku,
                link_token,
                success_url,
            ))
            .send()
            .await
            .context("creem checkouts.create request")?;

        let status = res.status();
        let body = res.text().await.context("creem response body")?;
        if !status.is_success() {
            return Err(anyhow!(
                "creem checkouts.create failed ({status}): {}",
                redact_secrets(&body)
            ));
        }
        serde_json::from_str(&body).context("parse creem checkout")
    }
}

/// JSON body for `POST /v1/checkouts`.
///
/// `request_id` and `metadata.link_token` carry the link token so webhooks can
/// find the pending entitlement; the checkout id is stored on the row too.
pub fn checkout_body(
    product_id: &str,
    plan_sku: &str,
    link_token: &str,
    success_url: &str,
) -> Value {
    json!({
        "product_id": product_id,
        "units": 1,
        "request_id": link_token,
        "success_url": success_url,
        "metadata": { "plan_sku": plan_sku, "link_token": link_token },
    })
}

fn redact_secrets(s: &str) -> String {
    // Avoid echoing accidental key material in error paths.
    if s.contains("creem_") || s.contains("whsec_") {
        "[redacted creem error body]".into()
    } else {
        s.chars().take(500).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkout_body_has_the_product_and_link_token() {
        let b = checkout_body("prod_1", "lifetime-3", "tok", "https://ok");
        assert_eq!(b["product_id"], "prod_1");
        assert_eq!(b["units"], 1);
        assert_eq!(b["request_id"], "tok");
        assert_eq!(b["metadata"]["link_token"], "tok");
        assert_eq!(b["metadata"]["plan_sku"], "lifetime-3");
        assert_eq!(b["success_url"], "https://ok");
    }

    #[test]
    fn redacts_key_material() {
        assert_eq!(
            redact_secrets("bad key creem_abc"),
            "[redacted creem error body]"
        );
        assert_eq!(redact_secrets("plain error"), "plain error");
    }

    #[tokio::test]
    async fn missing_api_key_fails_before_calling_creem() {
        let client = CreemClient::new(&CreemConfig::default());
        let err = client
            .create_checkout("prod", "all-access-3", "tok", "a")
            .await
            .unwrap_err();
        assert!(err.to_string().contains("CREEM__API_KEY"), "{err}");
    }
}
