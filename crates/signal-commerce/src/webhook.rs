//! Creem webhooks: signature check and event handling.
//!
//! - `checkout.completed` with a paid order marks the pending entitlement paid
//!   (matched by `request_id` / `metadata.link_token`, else by checkout id), so
//!   `!link` can bind it. Lifetime purchases end here: no subscription follows.
//! - `subscription.*` events carry the subscription's current state; we map its
//!   `status` onto the entitlement, so events arriving out of order still
//!   converge. `subscription.paid` (first payment and every renewal) keeps
//!   access on; `subscription.expired` (period ended unpaid) ends it.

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

use crate::config::CreemConfig;
use crate::creem_client::PAST_DUE_GRACE_DAYS;
use crate::sku::{plan_sku_str, sku_for_product};

type HmacSha256 = Hmac<Sha256>;

const MAX_SEEN_EVENTS: usize = 10_000;

/// In-memory idempotency set for webhook event ids (Creem keeps the id on retries).
#[derive(Default)]
pub struct SeenEvents {
    inner: Mutex<HashSet<String>>,
}

impl SeenEvents {
    pub fn contains(&self, event_id: &str) -> bool {
        self.inner.lock().unwrap().contains(event_id)
    }

    /// Record a handled event. Only call after it succeeded, so a failed
    /// attempt is processed again when Creem retries it.
    pub fn insert(&self, event_id: &str) {
        let mut guard = self.inner.lock().unwrap();
        if guard.len() >= MAX_SEEN_EVENTS {
            guard.clear();
        }
        guard.insert(event_id.to_string());
    }
}

/// Webhook body: `{ id, eventType, created_at, object }`.
#[derive(Debug, Deserialize)]
pub struct CreemEvent {
    pub id: String,
    #[serde(rename = "eventType")]
    pub event_type: String,
    #[serde(default)]
    pub object: Value,
}

/// Verify `creem-signature`: hex HMAC-SHA256 of the raw body, keyed with the
/// webhook secret, compared in constant time.
pub fn verify_signature(payload: &[u8], signature: &str, secret: &str) -> Result<(), String> {
    let secret = secret.trim();
    if secret.is_empty() {
        return Err("webhook secret not configured".into());
    }
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| "invalid webhook secret".to_string())?;
    mac.update(payload);
    let expected = hex::encode(mac.finalize().into_bytes());
    let signature = signature.trim().to_ascii_lowercase();
    if signature.len() == expected.len()
        && bool::from(signature.as_bytes().ct_eq(expected.as_bytes()))
    {
        Ok(())
    } else {
        Err("creem-signature mismatch".into())
    }
}

pub async fn handle_event(
    store: &Arc<EntitlementsStore>,
    creem: &CreemConfig,
    event: CreemEvent,
) -> Result<(), String> {
    let kind = event.event_type.as_str();
    if kind == "checkout.completed" {
        on_checkout_completed(store, &event.object).await
    } else if kind.starts_with("subscription.") {
        on_subscription_event(store, creem, kind, &event.object).await
    } else {
        info!(event_type = kind, "Ignoring unhandled Creem event");
        Ok(())
    }
}

fn str_field<'a>(data: &'a Value, key: &str) -> Option<&'a str> {
    data.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// Id of a field that Creem sends either as an id string or an expanded object.
fn id_of(data: &Value, key: &str) -> Option<String> {
    match data.get(key)? {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Object(_) => data
            .get(key)
            .and_then(|o| str_field(o, "id"))
            .map(str::to_string),
        _ => None,
    }
}

/// The pending link token this payload belongs to: `request_id` or metadata
/// first, then (for checkouts) the checkout id stored when it was created.
fn pending_token(
    store: &EntitlementsStore,
    data: &Value,
    checkout_id: Option<&str>,
) -> Option<String> {
    let candidates = [
        str_field(data, "request_id"),
        data.get("metadata")
            .and_then(|m| str_field(m, "link_token")),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|t| store.get_pending(t).is_some())
        .map(str::to_string)
        .or_else(|| checkout_id.and_then(|id| store.pending_token_for_checkout(id)))
}

async fn on_checkout_completed(store: &Arc<EntitlementsStore>, data: &Value) -> Result<(), String> {
    let order = data.get("order").cloned().unwrap_or(Value::Null);
    let order_status = str_field(&order, "status").unwrap_or("");
    if order_status != "paid" {
        info!(
            order_status,
            "checkout.completed without a paid order; waiting"
        );
        return Ok(());
    }
    let checkout_id = str_field(data, "id");
    let Some(token) = pending_token(store, data, checkout_id) else {
        info!(
            ?checkout_id,
            "checkout.completed for no known pending code; ignoring"
        );
        return Ok(());
    };
    let customer = id_of(data, "customer");
    let subscription = id_of(data, "subscription");
    let order_id = str_field(&order, "id").map(str::to_string);
    store
        .with_disk_lock(|s| {
            s.attach_billing_ids_to_pending(
                &token,
                customer.clone(),
                subscription.clone(),
                order_id.clone(),
            )
        })
        .await??;
    info!(link_token = %token, "Checkout paid; pending entitlement ready for !link");
    Ok(())
}

async fn on_subscription_event(
    store: &Arc<EntitlementsStore>,
    creem: &CreemConfig,
    kind: &str,
    data: &Value,
) -> Result<(), String> {
    let Some(sub_id) = str_field(data, "id").map(str::to_string) else {
        warn!(event_type = kind, "subscription event without id");
        return Ok(());
    };
    let (status, expires) = map_subscription(kind, data, Utc::now());

    if store.find_by_subscription_id(&sub_id).is_none() {
        // First event for this subscription: a paid-up subscription unlocks the
        // pending code, so `!link` works even before checkout.completed.
        match pending_token(store, data, None) {
            Some(token) if status == EntitlementStatus::Active => {
                let customer = id_of(data, "customer");
                let payment = id_of(data, "last_transaction")
                    .or_else(|| str_field(data, "last_transaction_id").map(str::to_string));
                let sub = sub_id.clone();
                store
                    .with_disk_lock(|s| {
                        s.attach_billing_ids_to_pending(
                            &token,
                            customer.clone(),
                            Some(sub.clone()),
                            payment.clone(),
                        )
                    })
                    .await??;
                info!(link_token = %token, %sub_id, "Subscription active; pending entitlement ready");
            }
            _ => info!(event_type = kind, %sub_id, "No entitlement for subscription; ignoring"),
        }
        return Ok(());
    }

    // A plan change (upgrade in the portal or via the API) switches the product.
    if let Some(sku) = id_of(data, "product").and_then(|p| sku_for_product(&p, creem)) {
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

/// Map a Creem subscription event to (status, new `expires_at`).
///
/// - `active` / `trialing` (and any `subscription.paid`): access, no expiry.
/// - `scheduled_cancel`: access until `current_period_end_date`, the end of the
///   period already paid for; Creem then sends `canceled`.
/// - `past_due`: access during a 7-day grace while Creem retries the payment.
/// - `canceled`, `unpaid`, `paused`, and `subscription.expired` (period ended
///   unpaid; Creem leaves `status` unchanged on that event): no access.
pub fn map_subscription(
    kind: &str,
    data: &Value,
    now: DateTime<Utc>,
) -> (EntitlementStatus, Option<Option<DateTime<Utc>>>) {
    let revoked = (EntitlementStatus::Canceled, Some(None));
    let grace = Some(Some(now + Duration::days(PAST_DUE_GRACE_DAYS)));
    if kind == "subscription.expired" {
        return revoked;
    }
    if kind == "subscription.paid" {
        return (EntitlementStatus::Active, Some(None));
    }
    let period_end = str_field(data, "current_period_end_date")
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.with_timezone(&Utc))
        .filter(|d| *d > now);

    match str_field(data, "status").unwrap_or("") {
        "active" | "trialing" => (EntitlementStatus::Active, Some(None)),
        "scheduled_cancel" => match period_end {
            Some(end) => (EntitlementStatus::Active, Some(Some(end))),
            None => revoked,
        },
        "past_due" => (EntitlementStatus::PastDue, grace),
        "canceled" | "unpaid" | "paused" | "expired" => revoked,
        other => {
            warn!(
                status = other,
                "Unknown Creem subscription status; treating as past due"
            );
            (EntitlementStatus::PastDue, grace)
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    /// Sign like Creem does, for tests across the crate.
    pub fn sign(secret: &str, body: &[u8]) -> String {
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body);
        hex::encode(mac.finalize().into_bytes())
    }

    #[test]
    fn verify_signature_accepts_valid_and_rejects_tampering() {
        let body = br#"{"eventType":"checkout.completed"}"#;
        let sig = sign("whsec_test", body);
        assert!(verify_signature(body, &sig, "whsec_test").is_ok());
        assert!(verify_signature(body, &sig.to_uppercase(), "whsec_test").is_ok());
        assert!(verify_signature(b"{ }", &sig, "whsec_test")
            .unwrap_err()
            .contains("mismatch"));
        assert!(verify_signature(body, &sig, "other").is_err());
        assert!(verify_signature(body, "", "whsec_test").is_err());
        assert!(verify_signature(body, &sig, "  ").is_err());
    }

    #[test]
    fn seen_events_record_only_what_was_inserted() {
        let seen = SeenEvents::default();
        assert!(!seen.contains("a"));
        seen.insert("a");
        assert!(seen.contains("a"));
    }

    #[test]
    fn id_of_reads_strings_and_objects() {
        let v = json!({ "a": "cust_1", "b": { "id": "sub_1" }, "c": null, "d": "" });
        assert_eq!(id_of(&v, "a").as_deref(), Some("cust_1"));
        assert_eq!(id_of(&v, "b").as_deref(), Some("sub_1"));
        assert_eq!(id_of(&v, "c"), None);
        assert_eq!(id_of(&v, "d"), None);
        assert_eq!(id_of(&v, "missing"), None);
    }

    #[test]
    fn subscription_status_mapping() {
        let now = Utc::now();
        let later = (now + Duration::days(20)).to_rfc3339();
        let earlier = (now - Duration::days(1)).to_rfc3339();
        let map = |kind: &str, v: Value| map_subscription(kind, &v, now);
        let days = |e: Option<Option<DateTime<Utc>>>| (e.unwrap().unwrap() - now).num_days();
        let revoked = (EntitlementStatus::Canceled, Some(None));

        for st in ["active", "trialing"] {
            assert_eq!(
                map("subscription.update", json!({ "status": st })),
                (EntitlementStatus::Active, Some(None))
            );
        }
        assert_eq!(
            map("subscription.paid", json!({ "status": "past_due" })),
            (EntitlementStatus::Active, Some(None)),
            "a payment restores access"
        );

        let (s, e) = map(
            "subscription.scheduled_cancel",
            json!({ "status": "scheduled_cancel", "current_period_end_date": later }),
        );
        assert_eq!(s, EntitlementStatus::Active);
        assert_eq!(days(e), 20, "access runs to the period end");
        assert_eq!(
            map(
                "subscription.update",
                json!({ "status": "scheduled_cancel", "current_period_end_date": earlier })
            ),
            revoked
        );

        for st in ["past_due", "weird"] {
            let (s, e) = map("subscription.past_due", json!({ "status": st }));
            assert_eq!(s, EntitlementStatus::PastDue, "{st}");
            assert!((6..=7).contains(&days(e)), "{st}");
        }
        for st in ["canceled", "unpaid", "paused", "expired"] {
            assert_eq!(
                map("subscription.update", json!({ "status": st })),
                revoked,
                "{st}"
            );
        }
        assert_eq!(
            map("subscription.expired", json!({ "status": "active" })),
            revoked,
            "expired ends access even though Creem keeps the old status"
        );
    }
}
