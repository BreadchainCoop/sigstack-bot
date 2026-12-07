//! HTTP routes for checkout + Dodo Payments webhooks.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{Duration, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use signal_bot::entitlements_store::{EntitlementSource, EntitlementsStore};
use std::sync::Arc;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::{info, warn};

use crate::config::{Config, DodoConfig, SiteConfig};
use crate::dodo_client::{DodoClient, PENDING_TTL_HOURS};
use crate::sku::{parse_plan_sku, plan_sku_str, product_id_for, CHECKOUT_SKUS};
use crate::webhook::{handle_event, verify_signature, DodoEvent, SeenEvents};

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<EntitlementsStore>,
    pub dodo: DodoClient,
    pub dodo_cfg: DodoConfig,
    pub site: SiteConfig,
    pub webhook_secret: String,
    pub seen: Arc<SeenEvents>,
}

pub fn create_router(state: AppState, cors_origin: &str) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::exact(cors_origin.parse().unwrap_or_else(
            |_| {
                "https://breadchaincoop.github.io"
                    .parse()
                    .expect("static origin")
            },
        )))
        .allow_methods([axum::http::Method::POST, axum::http::Method::OPTIONS])
        .allow_headers([axum::http::header::CONTENT_TYPE, axum::http::header::ACCEPT]);

    Router::new()
        .route("/health", get(health))
        .route("/v1/checkout/sessions", post(create_checkout_session))
        .route("/v1/webhooks/dodo", post(dodo_webhook))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ok", "service": "signal-commerce" }))
}

#[derive(Debug, Deserialize)]
pub struct CreateCheckoutRequest {
    pub plan_sku: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateCheckoutResponse {
    pub url: String,
    pub plan_sku: String,
    /// Present so clients can show success copy without waiting on redirect query.
    pub link_token: String,
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: String,
}

async fn create_checkout_session(
    State(state): State<AppState>,
    Json(body): Json<CreateCheckoutRequest>,
) -> impl IntoResponse {
    let Some(sku) = parse_plan_sku(&body.plan_sku) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: format!(
                    "unknown plan_sku; expected one of: {}",
                    CHECKOUT_SKUS.map(plan_sku_str).join(", ")
                ),
            }),
        )
            .into_response();
    };

    let product_id = match product_id_for(sku, &state.dodo_cfg) {
        Ok(id) => id.to_string(),
        Err(e) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ErrorBody { error: e }),
            )
                .into_response();
        }
    };

    let link_token = new_link_token();
    let plan = plan_sku_str(sku).to_string();
    let expires_at = Utc::now() + Duration::hours(PENDING_TTL_HOURS);

    let pending_result = state
        .store
        .with_disk_lock(|s| {
            s.create_pending(
                link_token.clone(),
                sku,
                EntitlementSource::Paid,
                Some(expires_at),
                None,
                None,
            )
        })
        .await;

    match pending_result {
        Ok(Ok(_)) => {}
        Ok(Err(e)) => {
            warn!("create_pending rejected: {e}");
            return (
                StatusCode::CONFLICT,
                Json(ErrorBody {
                    error: "could not reserve link token".into(),
                }),
            )
                .into_response();
        }
        Err(e) => {
            warn!("create_pending failed: {e}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorBody {
                    error: "failed to create pending entitlement".into(),
                }),
            )
                .into_response();
        }
    }

    let base = state.site.public_base_url.trim_end_matches('/');
    let success_url = format!("{base}/checkout/success/?code={link_token}&plan={plan}");
    let cancel_url = format!("{base}/checkout/cancel/");

    let session = match state
        .dodo
        .create_checkout_session(&product_id, &plan, &link_token, &success_url, &cancel_url)
        .await
    {
        Ok(session) => session,
        Err(e) => {
            warn!("dodo checkout create failed: {e:#}");
            return (
                StatusCode::BAD_GATEWAY,
                Json(ErrorBody {
                    error: "checkout session create failed".into(),
                }),
            )
                .into_response();
        }
    };
    let Some(url) = session.checkout_url.filter(|u| !u.is_empty()) else {
        return (
            StatusCode::BAD_GATEWAY,
            Json(ErrorBody {
                error: "checkout session missing url".into(),
            }),
        )
            .into_response();
    };
    // Lets the webhook find this row even if Dodo does not copy metadata onto
    // the payment. A failure here is logged: metadata still links the two.
    let session_id = session.session_id.clone();
    if let Err(e) = state
        .store
        .with_disk_lock(|s| s.set_pending_checkout_id(&link_token, session_id.clone()))
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r)
    {
        warn!("could not record checkout session id: {e}");
    }
    info!(%plan, session_id = %session.session_id, "Created checkout session");
    (
        StatusCode::OK,
        Json(CreateCheckoutResponse {
            url,
            plan_sku: plan,
            link_token,
        }),
    )
        .into_response()
}

async fn dodo_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> impl IntoResponse {
    let header = |name: &str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string()
    };
    let webhook_id = header("webhook-id");
    let now = Utc::now().timestamp();
    if let Err(e) = verify_signature(
        &body,
        &webhook_id,
        &header("webhook-timestamp"),
        &header("webhook-signature"),
        &state.webhook_secret,
        now,
    ) {
        warn!("webhook signature rejected: {e}");
        return (StatusCode::BAD_REQUEST, Json(ErrorBody { error: e })).into_response();
    }
    if state.seen.contains(&webhook_id) {
        info!(%webhook_id, "Ignoring duplicate Dodo webhook");
        return StatusCode::OK.into_response();
    }

    let event: DodoEvent = match serde_json::from_slice(&body) {
        Ok(e) => e,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ErrorBody {
                    error: format!("invalid event json: {e}"),
                }),
            )
                .into_response();
        }
    };

    match handle_event(&state.store, &state.dodo_cfg, event).await {
        Ok(()) => {
            state.seen.insert(&webhook_id);
            StatusCode::OK.into_response()
        }
        Err(e) => {
            warn!("webhook handler error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorBody { error: e }),
            )
                .into_response()
        }
    }
}

fn new_link_token() -> String {
    let mut bytes = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// Build [`AppState`] from loaded config (tests + main).
pub fn state_from_parts(store: Arc<EntitlementsStore>, dodo: DodoClient, cfg: &Config) -> AppState {
    AppState {
        store,
        dodo,
        dodo_cfg: cfg.dodo.clone(),
        site: cfg.site.clone(),
        webhook_secret: cfg.dodo.webhook_secret.clone(),
        seen: Arc::new(SeenEvents::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::webhook::tests::sign;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use dstack_client::DstackClient;
    use serde_json::json;
    use signal_bot::entitlements_store::{EntitlementStatus, PlanSku};
    use tower::ServiceExt;
    use wiremock::matchers::{body_partial_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const SECRET: &str = "whsec_dGVzdC1zZWNyZXQtZm9yLXNpZ3N0YWNr";

    async fn test_store(path: std::path::PathBuf) -> Arc<EntitlementsStore> {
        EntitlementsStore::with_test_key(DstackClient::new("/x"), path, [3u8; 32]).await
    }

    fn test_cfg(api_base: Option<String>) -> Config {
        Config {
            dodo: DodoConfig {
                api_key: "dodo_test_x".into(),
                webhook_secret: SECRET.into(),
                api_base: api_base.unwrap_or_default(),
                product_all_access_3: "pdt_3".into(),
                product_all_access_10: "pdt_10".into(),
                product_lifetime_3: "pdt_life_3".into(),
                ..DodoConfig::default()
            },
            ..Config::default()
        }
    }

    async fn app_with(store: Arc<EntitlementsStore>, cfg: &Config) -> Router {
        let dodo = DodoClient::new(&cfg.dodo);
        create_router(state_from_parts(store, dodo, cfg), &cfg.site.cors_origin)
    }

    async fn post_checkout(app: Router, sku: &str) -> axum::http::Response<Body> {
        app.oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/checkout/sessions")
                .header("content-type", "application/json")
                .body(Body::from(format!(r#"{{"plan_sku":"{sku}"}}"#)))
                .unwrap(),
        )
        .await
        .unwrap()
    }

    async fn post_webhook(app: Router, id: &str, payload: serde_json::Value) -> StatusCode {
        let body = serde_json::to_vec(&payload).unwrap();
        let ts = Utc::now().timestamp();
        let sig = sign(SECRET, id, ts, &body);
        app.oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/webhooks/dodo")
                .header("webhook-id", id)
                .header("webhook-timestamp", ts.to_string())
                .header("webhook-signature", sig)
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
        .status()
    }

    async fn pending(store: &Arc<EntitlementsStore>, token: &str, sku: PlanSku) {
        store
            .create_pending(token.into(), sku, EntitlementSource::Paid, None, None, None)
            .unwrap();
        store.flush().await.unwrap();
    }

    /// A pending row already marked paid with subscription `sub_id`.
    async fn paid_sub(store: &Arc<EntitlementsStore>, token: &str, sub_id: &str) {
        pending(store, token, PlanSku::AllAccess3).await;
        store
            .attach_billing_ids_to_pending(
                token,
                Some("cus_1".into()),
                Some(sub_id.into()),
                Some("pay_1".into()),
            )
            .unwrap();
        store.flush().await.unwrap();
    }

    #[tokio::test]
    async fn health_ok() {
        let dir = tempfile::tempdir().unwrap();
        let app = app_with(test_store(dir.path().join("e.enc")).await, &test_cfg(None)).await;
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn checkout_unknown_sku() {
        let dir = tempfile::tempdir().unwrap();
        let app = app_with(test_store(dir.path().join("e.enc")).await, &test_cfg(None)).await;
        assert_eq!(
            post_checkout(app, "nope").await.status(),
            StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn checkout_closed_offer_without_product_is_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let app = app_with(test_store(dir.path().join("e.enc")).await, &test_cfg(None)).await;
        assert_eq!(
            post_checkout(app, "lifetime-10").await.status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[tokio::test]
    async fn checkout_creates_pending_and_returns_dodo_url() {
        let mock = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/checkouts"))
            .and(header("authorization", "Bearer dodo_test_x"))
            .and(body_partial_json(json!({
                "product_cart": [{ "product_id": "pdt_life_3", "quantity": 1 }],
                "metadata": { "plan_sku": "lifetime-3" }
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "session_id": "cks_1",
                "checkout_url": "https://test.checkout.dodopayments.com/session/cks_1"
            })))
            .expect(1)
            .mount(&mock)
            .await;

        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("e.enc")).await;
        let cfg = test_cfg(Some(mock.uri()));
        let res = post_checkout(app_with(store.clone(), &cfg).await, "lifetime-3").await;
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), 1024 * 64)
            .await
            .unwrap();
        let parsed: CreateCheckoutResponse = serde_json::from_slice(&bytes).unwrap();
        assert!(parsed.url.contains("checkout.dodopayments.com"));
        let row = store.get_pending(&parsed.link_token).unwrap();
        assert_eq!(row.plan_sku, PlanSku::Lifetime3);
        assert_eq!(row.source, EntitlementSource::Paid);
        assert_eq!(row.billing_checkout_id.as_deref(), Some("cks_1"));
        assert_eq!(
            store.pending_token_for_checkout("cks_1").as_deref(),
            Some(parsed.link_token.as_str())
        );
    }

    #[tokio::test]
    async fn checkout_dodo_error_is_bad_gateway() {
        let mock = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/checkouts"))
            .respond_with(ResponseTemplate::new(422).set_body_string("bad product"))
            .mount(&mock)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let app = app_with(
            test_store(dir.path().join("e.enc")).await,
            &test_cfg(Some(mock.uri())),
        )
        .await;
        assert_eq!(
            post_checkout(app, "all-access-3").await.status(),
            StatusCode::BAD_GATEWAY
        );
    }

    #[tokio::test]
    async fn checkout_without_url_is_bad_gateway() {
        let mock = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/checkouts"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "session_id": "cks_2", "checkout_url": null })),
            )
            .mount(&mock)
            .await;
        let dir = tempfile::tempdir().unwrap();
        let app = app_with(
            test_store(dir.path().join("e.enc")).await,
            &test_cfg(Some(mock.uri())),
        )
        .await;
        assert_eq!(
            post_checkout(app, "all-access-3").await.status(),
            StatusCode::BAD_GATEWAY
        );
    }

    #[tokio::test]
    async fn webhook_rejects_bad_signature() {
        let dir = tempfile::tempdir().unwrap();
        let app = app_with(test_store(dir.path().join("e.enc")).await, &test_cfg(None)).await;
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/webhooks/dodo")
                    .header("webhook-id", "msg_x")
                    .header("webhook-timestamp", Utc::now().timestamp().to_string())
                    .header("webhook-signature", "v1,AAAA")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn webhook_rejects_signed_invalid_json() {
        let dir = tempfile::tempdir().unwrap();
        let app = app_with(test_store(dir.path().join("e.enc")).await, &test_cfg(None)).await;
        let body = b"not json".to_vec();
        let ts = Utc::now().timestamp();
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/webhooks/dodo")
                    .header("webhook-id", "msg_j")
                    .header("webhook-timestamp", ts.to_string())
                    .header("webhook-signature", sign(SECRET, "msg_j", ts, &body))
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn payment_succeeded_marks_subscription_checkout_paid() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("e.enc")).await;
        pending(&store, "tok123", PlanSku::AllAccess3).await;
        let app = app_with(store.clone(), &test_cfg(None)).await;

        let status = post_webhook(
            app,
            "msg_1",
            json!({
                "business_id": "bus_1",
                "type": "payment.succeeded",
                "timestamp": "2026-12-07T00:00:00Z",
                "data": {
                    "payload_type": "Payment",
                    "payment_id": "pay_1",
                    "subscription_id": "sub_1",
                    "status": "succeeded",
                    "customer": { "customer_id": "cus_1", "email": "a@example.com", "name": "A" },
                    "metadata": { "link_token": "tok123", "plan_sku": "all-access-3" }
                }
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        store.reload().await.unwrap();
        let row = store.get_pending("tok123").unwrap();
        assert_eq!(row.billing_customer_id.as_deref(), Some("cus_1"));
        assert_eq!(row.billing_subscription_id.as_deref(), Some("sub_1"));
        assert_eq!(row.billing_payment_id.as_deref(), Some("pay_1"));
        assert_eq!(row.status, EntitlementStatus::Active);
        assert!(row.expires_at.is_none());
    }

    #[tokio::test]
    async fn payment_succeeded_finds_lifetime_checkout_by_session_id() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("e.enc")).await;
        pending(&store, "tok_life", PlanSku::Lifetime3).await;
        store
            .set_pending_checkout_id("tok_life", "cks_9".into())
            .unwrap();
        let app = app_with(store.clone(), &test_cfg(None)).await;

        let status = post_webhook(
            app,
            "msg_life",
            json!({
                "type": "payment.succeeded",
                "data": {
                    "payload_type": "Payment",
                    "payment_id": "pay_life",
                    "subscription_id": null,
                    "checkout_session_id": "cks_9",
                    "customer": { "customer_id": "cus_9" },
                    "metadata": {}
                }
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        store.reload().await.unwrap();
        let row = store.get_pending("tok_life").unwrap();
        assert_eq!(row.billing_payment_id.as_deref(), Some("pay_life"));
        assert!(row.billing_subscription_id.is_none());
    }

    #[tokio::test]
    async fn renewal_payment_keeps_linked_subscription_active() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("e.enc")).await;
        paid_sub(&store, "tok_r", "sub_r").await;
        store
            .update_by_subscription("sub_r", EntitlementStatus::PastDue, Some(Some(Utc::now())))
            .unwrap();
        let app = app_with(store.clone(), &test_cfg(None)).await;
        let status = post_webhook(
            app,
            "msg_r",
            json!({ "type": "payment.succeeded", "data": { "payment_id": "pay_2", "subscription_id": "sub_r", "metadata": {} } }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        store.reload().await.unwrap();
        let row = store.get_pending("tok_r").unwrap();
        assert_eq!(row.status, EntitlementStatus::Active);
        assert!(row.expires_at.is_none());
    }

    #[tokio::test]
    async fn unknown_payment_and_other_events_are_acknowledged() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("e.enc")).await;
        let cfg = test_cfg(None);
        for (id, payload) in [
            (
                "m1",
                json!({ "type": "payment.succeeded", "data": { "payment_id": "p", "metadata": {} } }),
            ),
            ("m2", json!({ "type": "refund.succeeded", "data": {} })),
            (
                "m3",
                json!({ "type": "subscription.active", "data": { "status": "active" } }),
            ),
            (
                "m4",
                json!({ "type": "subscription.active", "data": { "subscription_id": "sub_none", "status": "active" } }),
            ),
            (
                "m5",
                json!({ "type": "subscription.updated", "data": { "subscription_id": "sub_none", "status": "pending" } }),
            ),
        ] {
            let status = post_webhook(app_with(store.clone(), &cfg).await, id, payload).await;
            assert_eq!(status, StatusCode::OK, "{id}");
        }
    }

    #[tokio::test]
    async fn subscription_active_attaches_pending_by_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("e.enc")).await;
        pending(&store, "tok_sa", PlanSku::AllAccess10).await;
        let app = app_with(store.clone(), &test_cfg(None)).await;
        let status = post_webhook(
            app,
            "msg_sa",
            json!({
                "type": "subscription.active",
                "data": {
                    "payload_type": "Subscription",
                    "subscription_id": "sub_sa",
                    "status": "active",
                    "customer": { "customer_id": "cus_sa" },
                    "metadata": { "link_token": "tok_sa" }
                }
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        store.reload().await.unwrap();
        let row = store.get_pending("tok_sa").unwrap();
        assert_eq!(row.billing_subscription_id.as_deref(), Some("sub_sa"));
    }

    #[tokio::test]
    async fn subscription_lifecycle_hold_recover_cancel_expire() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("e.enc")).await;
        paid_sub(&store, "tok_h", "sub_h").await;
        let cfg = test_cfg(None);
        let mut n = 0;
        let mut send = |status: &'static str, extra: serde_json::Value| {
            n += 1;
            let mut data = json!({ "subscription_id": "sub_h", "status": status });
            data.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let (store, cfg) = (store.clone(), cfg.clone());
            async move {
                let app = app_with(store.clone(), &cfg).await;
                let event = json!({ "type": format!("subscription.{status}"), "data": data });
                let code = post_webhook(app, &format!("msg_{n}"), event).await;
                assert_eq!(code, StatusCode::OK);
                store.reload().await.unwrap();
                store.get_pending("tok_h").unwrap()
            }
        };

        let row = send("on_hold", json!({})).await;
        assert_eq!(
            row.status,
            EntitlementStatus::Canceled,
            "on hold removes access"
        );

        let row = send("active", json!({})).await;
        assert_eq!(row.status, EntitlementStatus::Active, "payment fixed");
        assert!(row.expires_at.is_none());

        let period_end = (Utc::now() + chrono::Duration::days(12)).to_rfc3339();
        let row = send(
            "cancelled",
            json!({ "cancel_at_next_billing_date": true, "next_billing_date": period_end }),
        )
        .await;
        assert_eq!(row.status, EntitlementStatus::Active);
        let days = (row.expires_at.unwrap() - Utc::now()).num_days();
        assert!((11..=12).contains(&days), "{days}");

        let row = send("expired", json!({})).await;
        assert_eq!(row.status, EntitlementStatus::Canceled);
    }

    #[tokio::test]
    async fn plan_change_switches_the_plan() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("e.enc")).await;
        paid_sub(&store, "tok_p", "sub_p").await;
        let cfg = test_cfg(None);
        let event = |product: &str| {
            json!({ "type": "subscription.plan_changed", "data": {
                "subscription_id": "sub_p", "status": "active", "product_id": product
            } })
        };
        let code = post_webhook(
            app_with(store.clone(), &cfg).await,
            "msg_p1",
            event("pdt_10"),
        )
        .await;
        assert_eq!(code, StatusCode::OK);
        store.reload().await.unwrap();
        assert_eq!(
            store.get_pending("tok_p").unwrap().plan_sku,
            PlanSku::AllAccess10
        );

        // An unknown product leaves the plan alone.
        let code = post_webhook(
            app_with(store.clone(), &cfg).await,
            "msg_p2",
            event("pdt_other"),
        )
        .await;
        assert_eq!(code, StatusCode::OK);
        store.reload().await.unwrap();
        assert_eq!(
            store.get_pending("tok_p").unwrap().plan_sku,
            PlanSku::AllAccess10
        );
    }

    #[tokio::test]
    async fn duplicate_webhook_is_applied_once() {
        let dir = tempfile::tempdir().unwrap();
        let store = test_store(dir.path().join("e.enc")).await;
        paid_sub(&store, "tok_d", "sub_d").await;
        let cfg = test_cfg(None);
        let dodo = DodoClient::new(&cfg.dodo);
        let state = state_from_parts(store.clone(), dodo, &cfg);
        let event = json!({ "type": "subscription.expired", "data": { "subscription_id": "sub_d", "status": "expired" } });

        let first = post_webhook(
            create_router(state.clone(), &cfg.site.cors_origin),
            "msg_dup",
            event.clone(),
        )
        .await;
        assert_eq!(first, StatusCode::OK);
        assert!(state.seen.contains("msg_dup"));
        // Reactivate by hand; the replayed event must not cancel it again.
        store
            .update_by_subscription("sub_d", EntitlementStatus::Active, Some(None))
            .unwrap();
        let again = post_webhook(
            create_router(state, &cfg.site.cors_origin),
            "msg_dup",
            event,
        )
        .await;
        assert_eq!(again, StatusCode::OK);
        assert_eq!(
            store.get_pending("tok_d").unwrap().status,
            EntitlementStatus::Active
        );
    }
}
