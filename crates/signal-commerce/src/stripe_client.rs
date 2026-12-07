//! Minimal Stripe Checkout Sessions client (reqwest).

use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;

use crate::config::StripeConfig;

pub const PENDING_TTL_HOURS: i64 = 48;
pub const PAST_DUE_GRACE_DAYS: i64 = 7;

#[derive(Clone)]
pub struct StripeClient {
    http: Client,
    secret_key: String,
    api_base: String,
    api_version: String,
}

#[derive(Debug, Deserialize)]
pub struct CheckoutSession {
    pub id: String,
    pub url: Option<String>,
    pub customer: Option<Value>,
    pub subscription: Option<Value>,
    pub metadata: Option<CheckoutMetadata>,
    pub payment_status: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct CheckoutMetadata {
    pub plan_sku: Option<String>,
    pub link_token: Option<String>,
}

impl StripeClient {
    pub fn new(cfg: &StripeConfig) -> Result<Self> {
        Ok(Self {
            http: Client::new(),
            secret_key: cfg.secret_key.clone(),
            api_base: cfg.api_base.trim_end_matches('/').to_string(),
            api_version: cfg.api_version.clone(),
        })
    }

    /// Create a Checkout Session: a subscription, or a one-time payment for
    /// one-time SKUs (the limited lifetime offer).
    pub async fn create_checkout_session(
        &self,
        price_id: &str,
        plan_sku: &str,
        link_token: &str,
        success_url: &str,
        cancel_url: &str,
        one_time: bool,
    ) -> Result<CheckoutSession> {
        if self.secret_key.trim().is_empty() {
            return Err(anyhow!("STRIPE__SECRET_KEY is not configured"));
        }
        let url = format!("{}/v1/checkout/sessions", self.api_base);
        let params = checkout_params(
            price_id,
            plan_sku,
            link_token,
            success_url,
            cancel_url,
            one_time,
        );

        let res = self
            .http
            .post(&url)
            .basic_auth(&self.secret_key, None::<&str>)
            .header("Stripe-Version", &self.api_version)
            .form(&params)
            .send()
            .await
            .context("stripe checkout.sessions.create request")?;

        let status = res.status();
        let body = res.text().await.context("stripe response body")?;
        if !status.is_success() {
            return Err(anyhow!(
                "stripe checkout.sessions.create failed ({status}): {}",
                redact_secrets(&body)
            ));
        }
        serde_json::from_str(&body).context("parse checkout session")
    }
}

/// Form fields for `POST /v1/checkout/sessions`.
///
/// Subscriptions (monthly, yearly) use `mode=subscription` and copy the metadata
/// onto the subscription so later subscription events can find the entitlement.
/// One-time SKUs use `mode=payment`: there is no subscription, so the
/// `checkout.session.completed` webhook alone activates access, with no expiry.
pub fn checkout_params<'a>(
    price_id: &'a str,
    plan_sku: &'a str,
    link_token: &'a str,
    success_url: &'a str,
    cancel_url: &'a str,
    one_time: bool,
) -> Vec<(&'static str, &'a str)> {
    let mut params = vec![
        ("ui_mode", "hosted_page"),
        ("mode", if one_time { "payment" } else { "subscription" }),
        ("billing_address_collection", "auto"),
        ("phone_number_collection[enabled]", "false"),
        ("automatic_tax[enabled]", "false"),
        ("allow_promotion_codes", "false"),
        ("submit_type", "auto"),
        ("integration_identifier", "hosted_web_0001"),
        ("origin_context", "web"),
        ("line_items[0][price]", price_id),
        ("line_items[0][quantity]", "1"),
        ("success_url", success_url),
        ("cancel_url", cancel_url),
        ("metadata[plan_sku]", plan_sku),
        ("metadata[link_token]", link_token),
        ("client_reference_id", link_token),
    ];
    if one_time {
        params.extend([
            ("customer_creation", "always"),
            ("payment_intent_data[metadata][plan_sku]", plan_sku),
            ("payment_intent_data[metadata][link_token]", link_token),
        ]);
    } else {
        params.extend([
            ("payment_method_collection", "always"),
            ("subscription_data[metadata][plan_sku]", plan_sku),
            ("subscription_data[metadata][link_token]", link_token),
        ]);
    }
    params
}

fn redact_secrets(s: &str) -> String {
    // Avoid echoing accidental key material in error paths.
    if s.contains("sk_") || s.contains("rk_") || s.contains("whsec_") {
        "[redacted stripe error body]".into()
    } else {
        s.chars().take(500).collect()
    }
}

/// Extract a Stripe id string from a JSON value that may be a string or expanded object.
pub fn stripe_id(value: &Option<Value>) -> Option<String> {
    match value {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        Some(Value::Object(map)) => map
            .get("id")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn get<'a>(params: &[(&str, &'a str)], key: &str) -> Option<&'a str> {
        params.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }

    #[test]
    fn subscription_params_carry_subscription_metadata() {
        let p = checkout_params("price_m", "all-access-3", "tok", "ok", "no", false);
        assert_eq!(get(&p, "mode"), Some("subscription"));
        assert_eq!(get(&p, "line_items[0][price]"), Some("price_m"));
        assert_eq!(
            get(&p, "subscription_data[metadata][link_token]"),
            Some("tok")
        );
        assert_eq!(get(&p, "payment_method_collection"), Some("always"));
        assert_eq!(get(&p, "customer_creation"), None);
    }

    #[test]
    fn one_time_params_use_payment_mode_without_subscription_fields() {
        let p = checkout_params("price_l", "lifetime-3", "tok", "ok", "no", true);
        assert_eq!(get(&p, "mode"), Some("payment"));
        assert_eq!(get(&p, "customer_creation"), Some("always"));
        assert_eq!(get(&p, "metadata[link_token]"), Some("tok"));
        assert_eq!(
            get(&p, "payment_intent_data[metadata][plan_sku]"),
            Some("lifetime-3")
        );
        assert!(p.iter().all(|(k, _)| !k.starts_with("subscription_data")));
        assert_eq!(get(&p, "payment_method_collection"), None);
    }

    #[test]
    fn stripe_id_from_string_or_object() {
        assert_eq!(
            stripe_id(&Some(Value::String("cus_1".into()))).as_deref(),
            Some("cus_1")
        );
        assert_eq!(
            stripe_id(&Some(json!({"id": "sub_1"}))).as_deref(),
            Some("sub_1")
        );
        assert!(stripe_id(&None).is_none());
    }
}
