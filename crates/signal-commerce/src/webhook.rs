//! Dodo Payments webhooks: Standard Webhooks signature check and event handling.
//!
//! - `payment.succeeded` with our checkout metadata (or checkout session id)
//!   marks the pending entitlement paid, so `!link` can bind it. Only a settled
//!   payment fires this event, so slow payment methods cannot grant access early.
//! - `subscription.*` events carry the subscription's current state; we map its
//!   `status` (not the event name) onto the entitlement, so events arriving out
//!   of order still converge on the right answer.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use serde_json::Value;
use sha2::Sha256;
use signal_bot::entitlements_store::{EntitlementStatus, EntitlementsStore};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use subtle::ConstantTimeEq;
use tracing::{info, warn};

use crate::config::DodoConfig;
use crate::dodo_client::PAST_DUE_GRACE_DAYS;
use crate::sku::{plan_sku_str, sku_for_product};

type HmacSha256 = Hmac<Sha256>;

const MAX_SEEN_EVENTS: usize = 10_000;
const SIGNATURE_TOLERANCE_SECS: i64 = 300;

/// In-memory idempotency set for webhook ids (`webhook-id` header).
#[derive(Default)]
pub struct SeenEvents {
    inner: Mutex<HashSet<String>>,
}

impl SeenEvents {
    pub fn contains(&self, event_id: &str) -> bool {
        self.inner.lock().unwrap().contains(event_id)
    }

    /// Record a handled event. Only call after it succeeded, so a failed
    /// attempt is processed again when Dodo retries it.
    pub fn insert(&self, event_id: &str) {
        let mut guard = self.inner.lock().unwrap();
        if guard.len() >= MAX_SEEN_EVENTS {
            guard.clear();
        }
        guard.insert(event_id.to_string());
    }
}

/// Webhook body: `{ business_id, type, timestamp, data: { payload_type, … } }`.
#[derive(Debug, Deserialize)]
pub struct DodoEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    #[serde(default)]
    pub data: Value,
}

/// Verify a Standard Webhooks signature.
///
/// Signed content is `{webhook-id}.{webhook-timestamp}.{raw body}`, HMAC-SHA256
/// keyed with the base64 part of the `whsec_…` secret. `webhook-signature` holds
/// space-separated `v1,<base64>` entries; any match passes.
pub fn verify_signature(
    payload: &[u8],
    webhook_id: &str,
    timestamp: &str,
    signature_header: &str,
    secret: &str,
    now_unix: i64,
) -> Result<(), String> {
    let secret = secret.trim();
    if secret.is_empty() {
        return Err("webhook secret not configured".into());
    }
    if webhook_id.is_empty() {
        return Err("missing webhook-id".into());
    }
    let t: i64 = timestamp
        .trim()
        .parse()
        .map_err(|_| "missing or invalid webhook-timestamp".to_string())?;
    if (now_unix - t).abs() > SIGNATURE_TOLERANCE_SECS {
        return Err("webhook-timestamp outside tolerance".into());
    }
    let key = BASE64
        .decode(secret.strip_prefix("whsec_").unwrap_or(secret))
        .map_err(|_| "invalid webhook secret".to_string())?;
    let mut mac =
        HmacSha256::new_from_slice(&key).map_err(|_| "invalid webhook secret".to_string())?;
    mac.update(webhook_id.as_bytes());
    mac.update(b".");
    mac.update(timestamp.trim().as_bytes());
    mac.update(b".");
    mac.update(payload);
    let expected = BASE64.encode(mac.finalize().into_bytes());

    let ok = signature_header.split_whitespace().any(|entry| {
        entry.strip_prefix("v1,").is_some_and(|sig| {
            sig.len() == expected.len() && bool::from(sig.as_bytes().ct_eq(expected.as_bytes()))
        })
    });
    if ok {
        Ok(())
    } else {
        Err("webhook-signature mismatch".into())
    }
}

pub async fn handle_event(
    store: &Arc<EntitlementsStore>,
    dodo: &DodoConfig,
    event: DodoEvent,
) -> Result<(), String> {
    let kind = event.event_type.as_str();
    if kind == "payment.succeeded" {
        on_payment_succeeded(store, &event.data).await
    } else if kind.starts_with("subscription.") {
        on_subscription_event(store, dodo, kind, &event.data).await
    } else {
        info!(event_type = kind, "Ignoring unhandled Dodo event");
        Ok(())
    }
}

fn str_field<'a>(data: &'a Value, key: &str) -> Option<&'a str> {
    data.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

fn customer_id(data: &Value) -> Option<String> {
    data.get("customer")
        .and_then(|c| str_field(c, "customer_id"))
        .map(str::to_string)
}

/// The pending link token this payload belongs to: metadata first, then the
/// checkout session id we stored when creating the session.
fn pending_token(store: &EntitlementsStore, data: &Value) -> Option<String> {
    let from_metadata = data
        .get("metadata")
        .and_then(|m| str_field(m, "link_token"))
        .filter(|t| store.get_pending(t).is_some())
        .map(str::to_string);
    from_metadata.or_else(|| {
        str_field(data, "checkout_session_id").and_then(|id| store.pending_token_for_checkout(id))
    })
}

async fn on_payment_succeeded(store: &Arc<EntitlementsStore>, data: &Value) -> Result<(), String> {
    let payment_id = str_field(data, "payment_id").map(str::to_string);
    let subscription_id = str_field(data, "subscription_id").map(str::to_string);

    if let Some(token) = pending_token(store, data) {
        let customer = customer_id(data);
        store
            .with_disk_lock(|s| {
                s.attach_billing_ids_to_pending(
                    &token,
                    customer.clone(),
                    subscription_id.clone(),
                    payment_id.clone(),
                )
            })
            .await??;
        info!(link_token = %token, "Checkout paid; pending entitlement ready for !link");
        return Ok(());
    }

    // A renewal (or a payment after the code was already linked): keep access on.
    if let Some(sub_id) = subscription_id {
        if store.find_by_subscription_id(&sub_id).is_some() {
            store
                .with_disk_lock(|s| {
                    s.update_by_subscription(&sub_id, EntitlementStatus::Active, Some(None))
                })
                .await??;
            info!(%sub_id, "Renewal payment; entitlement active");
            return Ok(());
        }
    }
    info!(
        ?payment_id,
        "payment.succeeded for no known entitlement; ignoring"
    );
    Ok(())
}

async fn on_subscription_event(
    store: &Arc<EntitlementsStore>,
    dodo: &DodoConfig,
    kind: &str,
    data: &Value,
) -> Result<(), String> {
    let Some(sub_id) = str_field(data, "subscription_id").map(str::to_string) else {
        warn!(
            event_type = kind,
            "subscription event without subscription_id"
        );
        return Ok(());
    };
    let Some((status, expires)) = map_subscription(data, Utc::now()) else {
        info!(event_type = kind, %sub_id, "Subscription not yet started; nothing to do");
        return Ok(());
    };

    if store.find_by_subscription_id(&sub_id).is_none() {
        // First event for this subscription: attach it to the pending row if the
        // subscription is paid up, so `!link` works even before payment.succeeded.
        match pending_token(store, data) {
            Some(token) if status == EntitlementStatus::Active => {
                let customer = customer_id(data);
                let sub = sub_id.clone();
                store
                    .with_disk_lock(|s| {
                        s.attach_billing_ids_to_pending(
                            &token,
                            customer.clone(),
                            Some(sub.clone()),
                            None,
                        )
                    })
                    .await??;
                info!(link_token = %token, %sub_id, "Subscription active; pending entitlement ready");
            }
            _ => info!(event_type = kind, %sub_id, "No entitlement for subscription; ignoring"),
        }
        return Ok(());
    }

    // A plan change in the billing portal switches the product.
    if let Some(sku) = str_field(data, "product_id").and_then(|p| sku_for_product(p, dodo)) {
        let current = store.find_by_subscription_id(&sub_id).map(|r| r.plan_sku);
        if current.is_some_and(|c| c != sku) {
            store
                .with_disk_lock(|s| s.set_plan_by_subscription(&sub_id, sku))
                .await??;
            info!(%sub_id, plan = plan_sku_str(sku), "Plan changed");
        }
    }
    store
        .with_disk_lock(|s| s.update_by_subscription(&sub_id, status, expires))
        .await??;
    info!(event_type = kind, %sub_id, status = status.as_str(), "Updated entitlement from subscription");
    Ok(())
}

/// Map a Dodo subscription to (status, new `expires_at`), following Dodo's
/// guidance for each status. `None` means there is nothing to apply yet
/// (`pending`).
///
/// - `active`: access; ends at the period end if the customer scheduled a cancel.
/// - `past_due`: access until `past_due_ends_at` (or a 7-day grace).
/// - `cancelled`: access to the period end when cancelled at the next billing
///   date, otherwise none.
/// - `on_hold`, `paused`, `expired`, `failed`: no access. A later `active`
///   (payment fixed, unpaused) restores it.
pub fn map_subscription(
    data: &Value,
    now: DateTime<Utc>,
) -> Option<(EntitlementStatus, Option<Option<DateTime<Utc>>>)> {
    let future_date = |key: &str| {
        str_field(data, key)
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.with_timezone(&Utc))
            .filter(|d| *d > now)
    };
    let next_billing = future_date("next_billing_date");
    let ends_at_period_end = data
        .get("cancel_at_next_billing_date")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let period_end = next_billing.filter(|_| ends_at_period_end);
    let grace = future_date("past_due_ends_at")
        .unwrap_or_else(|| now + Duration::days(PAST_DUE_GRACE_DAYS));
    let revoked = (EntitlementStatus::Canceled, Some(None));

    match str_field(data, "status").unwrap_or("") {
        "active" => Some((EntitlementStatus::Active, Some(period_end))),
        "past_due" => Some((EntitlementStatus::PastDue, Some(Some(grace)))),
        "cancelled" => Some(match period_end {
            Some(end) => (EntitlementStatus::Active, Some(Some(end))),
            None => revoked,
        }),
        "on_hold" | "paused" | "expired" | "failed" => Some(revoked),
        "pending" => None,
        other => {
            warn!(
                status = other,
                "Unknown Dodo subscription status; treating as past due"
            );
            Some((EntitlementStatus::PastDue, Some(Some(grace))))
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    /// Sign like Dodo does, for tests across the crate.
    pub fn sign(secret: &str, id: &str, ts: i64, body: &[u8]) -> String {
        let key = BASE64
            .decode(secret.strip_prefix("whsec_").unwrap())
            .unwrap();
        let mut mac = HmacSha256::new_from_slice(&key).unwrap();
        mac.update(format!("{id}.{ts}.").as_bytes());
        mac.update(body);
        format!("v1,{}", BASE64.encode(mac.finalize().into_bytes()))
    }

    const SECRET: &str = "whsec_dGVzdC1zZWNyZXQtZm9yLXNpZ3N0YWNr";

    #[test]
    fn verify_signature_accepts_valid_and_any_of_several() {
        let body = br#"{"type":"payment.succeeded"}"#;
        let sig = sign(SECRET, "msg_1", 1_700_000_000, body);
        assert!(verify_signature(body, "msg_1", "1700000000", &sig, SECRET, 1_700_000_000).is_ok());
        let several = format!("v1,AAAA {sig}");
        assert!(
            verify_signature(body, "msg_1", "1700000000", &several, SECRET, 1_700_000_010).is_ok()
        );
    }

    #[test]
    fn verify_signature_rejects_tampering_and_old_timestamps() {
        let body = b"{}";
        let sig = sign(SECRET, "msg_1", 1_700_000_000, body);
        let wrong_body =
            verify_signature(b"{ }", "msg_1", "1700000000", &sig, SECRET, 1_700_000_000);
        assert!(wrong_body.unwrap_err().contains("mismatch"));
        let wrong_id = verify_signature(body, "msg_2", "1700000000", &sig, SECRET, 1_700_000_000);
        assert!(wrong_id.is_err());
        let late = verify_signature(body, "msg_1", "1700000000", &sig, SECRET, 1_700_000_600);
        assert!(late.unwrap_err().contains("tolerance"));
        assert!(verify_signature(body, "msg_1", "x", &sig, SECRET, 0).is_err());
        assert!(verify_signature(body, "", "1700000000", &sig, SECRET, 1_700_000_000).is_err());
        assert!(verify_signature(body, "msg_1", "1700000000", &sig, "", 1_700_000_000).is_err());
        assert!(
            verify_signature(body, "msg_1", "1700000000", &sig, "whsec_!!", 1_700_000_000).is_err()
        );
    }

    #[test]
    fn seen_events_record_only_what_was_inserted() {
        let seen = SeenEvents::default();
        assert!(!seen.contains("a"));
        seen.insert("a");
        assert!(seen.contains("a"));
    }

    #[test]
    fn subscription_status_mapping() {
        let now = Utc::now();
        let later = (now + Duration::days(20)).to_rfc3339();
        let soon = (now + Duration::days(3)).to_rfc3339();
        let earlier = (now - Duration::days(1)).to_rfc3339();
        let map = |v: serde_json::Value| map_subscription(&v, now).unwrap();
        let days = |e: Option<Option<DateTime<Utc>>>| (e.unwrap().unwrap() - now).num_days();

        assert_eq!(
            map(json!({"status": "active", "next_billing_date": later})),
            (EntitlementStatus::Active, Some(None))
        );
        let (s, e) = map(json!({
            "status": "active", "cancel_at_next_billing_date": true, "next_billing_date": later
        }));
        assert_eq!(s, EntitlementStatus::Active);
        assert_eq!(days(e), 20, "access runs to the period end");

        let (s, e) = map(json!({
            "status": "cancelled", "cancel_at_next_billing_date": true, "next_billing_date": later
        }));
        assert_eq!(s, EntitlementStatus::Active);
        assert_eq!(days(e), 20);
        assert_eq!(
            map(json!({"status": "cancelled", "next_billing_date": later})),
            (EntitlementStatus::Canceled, Some(None)),
            "an immediate cancel revokes now"
        );
        assert_eq!(
            map(
                json!({"status": "cancelled", "cancel_at_next_billing_date": true, "next_billing_date": earlier})
            ),
            (EntitlementStatus::Canceled, Some(None))
        );

        let (s, e) = map(json!({"status": "past_due", "past_due_ends_at": soon}));
        assert_eq!(s, EntitlementStatus::PastDue);
        assert_eq!(days(e), 3);
        for st in ["past_due", "weird"] {
            let (s, e) = map(json!({ "status": st }));
            assert_eq!(s, EntitlementStatus::PastDue, "{st}");
            assert!((6..=7).contains(&days(e)), "{st}");
        }
        for st in ["on_hold", "paused", "expired", "failed"] {
            assert_eq!(
                map(json!({ "status": st })),
                (EntitlementStatus::Canceled, Some(None)),
                "{st}"
            );
        }
        assert!(map_subscription(&json!({"status": "pending"}), now).is_none());
    }
}
