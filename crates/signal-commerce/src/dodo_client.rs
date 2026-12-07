//! Minimal Dodo Payments client (reqwest): Checkout Sessions only.
//!
//! Dodo is the merchant of record. One `POST /checkouts` call covers both
//! subscription products (monthly, yearly) and one-time products (the limited
//! lifetime offer); the product itself decides which it is.

use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::config::DodoConfig;

pub const PENDING_TTL_HOURS: i64 = 48;
pub const PAST_DUE_GRACE_DAYS: i64 = 7;

#[derive(Clone)]
pub struct DodoClient {
    http: Client,
    api_key: String,
    api_base: String,
}

#[derive(Debug, Deserialize)]
pub struct CheckoutSession {
    pub session_id: String,
    pub checkout_url: Option<String>,
}

impl DodoClient {
    pub fn new(cfg: &DodoConfig) -> Self {
        Self {
            http: Client::new(),
            api_key: cfg.api_key.clone(),
            api_base: cfg.base_url(),
        }
    }

    pub async fn create_checkout_session(
        &self,
        product_id: &str,
        plan_sku: &str,
        link_token: &str,
        return_url: &str,
        cancel_url: &str,
    ) -> Result<CheckoutSession> {
        if self.api_key.trim().is_empty() {
            return Err(anyhow!("DODO__API_KEY is not configured"));
        }
        let res = self
            .http
            .post(format!("{}/checkouts", self.api_base))
            .bearer_auth(&self.api_key)
            .json(&checkout_body(
                product_id, plan_sku, link_token, return_url, cancel_url,
            ))
            .send()
            .await
            .context("dodo checkouts.create request")?;

        let status = res.status();
        let body = res.text().await.context("dodo response body")?;
        if !status.is_success() {
            return Err(anyhow!(
                "dodo checkouts.create failed ({status}): {}",
                redact_secrets(&body)
            ));
        }
        serde_json::from_str(&body).context("parse dodo checkout session")
    }
}

/// JSON body for `POST /checkouts`.
///
/// `metadata` carries the link token so webhooks can find the pending
/// entitlement; the checkout session id is stored on the row as a fallback.
pub fn checkout_body(
    product_id: &str,
    plan_sku: &str,
    link_token: &str,
    return_url: &str,
    cancel_url: &str,
) -> Value {
    json!({
        "product_cart": [{ "product_id": product_id, "quantity": 1 }],
        "return_url": return_url,
        "cancel_url": cancel_url,
        "metadata": { "plan_sku": plan_sku, "link_token": link_token },
    })
}

fn redact_secrets(s: &str) -> String {
    // Avoid echoing accidental key material in error paths.
    if s.contains("dodo_test_") || s.contains("dodo_live_") || s.contains("whsec_") {
        "[redacted dodo error body]".into()
    } else {
        s.chars().take(500).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkout_body_has_one_product_and_link_metadata() {
        let b = checkout_body("pdt_1", "lifetime-3", "tok", "https://ok", "https://no");
        assert_eq!(b["product_cart"][0]["product_id"], "pdt_1");
        assert_eq!(b["product_cart"][0]["quantity"], 1);
        assert_eq!(b["metadata"]["link_token"], "tok");
        assert_eq!(b["metadata"]["plan_sku"], "lifetime-3");
        assert_eq!(b["return_url"], "https://ok");
        assert_eq!(b["cancel_url"], "https://no");
    }

    #[test]
    fn redacts_key_material() {
        assert_eq!(
            redact_secrets("bad key dodo_live_abc"),
            "[redacted dodo error body]"
        );
        assert_eq!(redact_secrets("plain error"), "plain error");
    }

    #[tokio::test]
    async fn missing_api_key_fails_before_calling_dodo() {
        let client = DodoClient::new(&DodoConfig::default());
        let err = client
            .create_checkout_session("pdt", "all-access-3", "tok", "a", "b")
            .await
            .unwrap_err();
        assert!(err.to_string().contains("DODO__API_KEY"), "{err}");
    }
}
