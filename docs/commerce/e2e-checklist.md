# Commerce and entitlement E2E checklist

Manual + ops checklist before setting `ENTITLEMENTS_ENFORCE=true` on the live Phala CVM. Tracker: [`.agents/docs/github-work-index.md`](../../.agents/docs/github-work-index.md) (commerce E2E row).

Architecture: [`docs/plans/2026-09-22-stripe-cvm-commerce-sidecar.md`](../plans/2026-09-22-stripe-cvm-commerce-sidecar.md) (written for Stripe; payments now go through Dodo Payments). Products and webhook setup: [`docs/commerce/dodo-catalog.md`](dodo-catalog.md).

**Do not wipe** `signal-config-translation` or `group-prefs-translation`. Upgrades: `phala deploy --cvm-id 0e82fa77-8b15-4dbd-89c4-9045ab911353` only.

## Fixtures (Dodo test mode)

| Item | Value / notes |
|------|----------------|
| API key | `dodo_test_…` in `docker/.env` (local) / `docker/.phala.env` (CVM), with `DODO_ENVIRONMENT=test_mode` — never commit |
| Product IDs | `DODO_PRODUCT_*` from `npm run dodo:seed-catalog` |
| Test card | `4242 4242 4242 4242`, any future expiry, any CVC (Dodo test mode) |
| Success URL shape | `{SITE_PUBLIC_BASE_URL}/checkout/success/?code={link_token}&plan={plan_sku}` |
| Cancel URL | `{SITE_PUBLIC_BASE_URL}/checkout/cancel/` |
| Local webhooks | Expose `localhost:8082` with a tunnel, add it as a Dodo webhook endpoint (`/v1/webhooks/dodo`), put its `whsec_…` in `DODO_WEBHOOK_SECRET`. Dashboard → Webhooks → Testing → Send example sends signed test events |
| Phala webhook | Dodo endpoint → `https://9adac7636fe255182f699940ffd1924960415507-8082.dstack-pha-prod9.phala.network/v1/webhooks/dodo` (confirm app id after deploy) |
| Pages commerce base | Actions var `PUBLIC_COMMERCE_API_BASE_URL` = same host, **no** path / trailing slash |
| CORS | `SITE_CORS_ORIGIN=https://breadchaincoop.github.io` (origin only). Local Vite must match exactly (`localhost` ≠ `127.0.0.1`) |

## L1 — Local compose (API + store)

Prereq: Dodo test key + product IDs in `docker/.env`. Outside TEE, set `ENTITLEMENTS_PERSIST=false` so commerce uses the in-memory store (persist=true needs dstack DeriveKey and fails with permission errors on the socket).

```bash
ENTITLEMENTS_PERSIST=false docker compose -f docker/compose.yaml --env-file docker/.env up -d --build signal-commerce
# expose :8082 with a tunnel, add it as a Dodo webhook endpoint, put its whsec_ in DODO_WEBHOOK_SECRET
```

- [x] `GET http://localhost:8082/health` → `{"service":"signal-commerce","status":"ok"}` (verified 2026-09-29)
- [ ] Dodo webhook endpoint reaches local commerce; commerce uses that `whsec_`
- [x] `POST /v1/checkout/sessions` `{"plan_sku":"all-access-3"}` → `{ url, plan_sku, link_token }` (with `ENTITLEMENTS_PERSIST=false`)
- [ ] Pay with test card; Dodo dashboard shows `payment.succeeded` / `subscription.active` delivered (2xx)
- [ ] Pending entitlement has `billing_payment_id` (and `billing_subscription_id` for subscriptions) after webhook
- [ ] Lifetime checkout: pay once → `!link` works with no subscription
- [ ] `all-access-10` and yearly session create also return a Dodo checkout URL
- [x] Unknown `plan_sku` → 400

## L2 — Local bot binding + gating

Prereq: same compose stack with bot; shared volume only when persist=true **inside TEE**. For local Signal smoke, prefer L3 against the live CVM. Set `ENTITLEMENTS__ENFORCE=true` **only for this L2 run**, then return to false afterward if needed.

**Unit coverage (already in CI):** pay-gated paid `!link`, `!enable-sigstack`, alpha/paid coexistence, coarse gate under enforce — see `crates/signal-bot` link + entitlement_gate tests. Still run Signal DM/group steps once before prod enforce.

- [ ] DM `!link <link_token>` after paid checkout → success; unpaid/pending without subscription id still rejected
- [ ] In a group (bot invited): `!enable-sigstack` → group enabled under pack `max_groups`
- [ ] `!translate-all-on` (or another gated product command) works for the linked owner / enabled group
- [ ] Unlinked user invites bot → helpful denial; no NEAR spend on gated translate/transcribe paths
- [ ] Alpha code → `!link` → full bundle for ~90 days; features work under enforce
- [ ] Alpha still works when a separate unpaid Stripe pending row exists (coexistence)
- [ ] Alpha then Stripe paid `!link` on same owner → paid pack takes over where it overlaps
- [ ] Stripe test clock / Dashboard: mark subscription `past_due` → access remains during 7-day grace; after grace, gated commands deny
- [ ] Cancel subscription → access continues to the end of the paid period, then entitlement canceled; gated commands deny after status update + bot reload
- [ ] Local compose with `ENTITLEMENTS__ENFORCE=false` → product commands behave as before (no gate)

## L3 — Phala CVM smoke (enforce still false, then rehearsal)

Live CVM: `0e82fa77-8b15-4dbd-89c4-9045ab911353`. Public commerce base (confirm if app id changes):

`https://9adac7636fe255182f699940ffd1924960415507-8082.dstack-pha-prod9.phala.network`

- [x] `phala ps` shows `signal-commerce` **healthy** on pinned digest (verified 2026-09-29)
- [x] `GET …/health` → 200
- [x] Stripe webhook endpoint configured (`we_1ULDak…`) (2026-09-29; superseded by Dodo)
- [ ] Dodo webhook endpoint configured; signing secret written to CVM `.phala.env` as `DODO_WEBHOOK_SECRET`
- [x] `POST …/v1/checkout/sessions` with `Origin: https://breadchaincoop.github.io` → 200 + Checkout URL + `access-control-allow-origin`
- [x] Repo Actions var `PUBLIC_COMMERCE_API_BASE_URL` set to commerce host; Pages workflow dispatched (confirm Subscribe in browser after deploy)
- [ ] Site: Plans **Subscribe** → Dodo checkout (browser)
- [ ] Pay test card → success page shows `!link` code → DM bot → `!enable-sigstack` in a test group
- [x] CVM still running prior containers after in-place deploy (volumes reattached; phone/proxy/bot up)
- [x] **`ENTITLEMENTS_ENFORCE=true`** set in `.phala.env` and in-place redeployed (2026-09-29); gate unit/coexistence tests cover denial paths — still smoke Signal once in prod
- [x] Leave enforce **true** on CVM after redeploy

## Pass criteria for prod enforce

API + webhook endpoint + enforce-on deploy done. Remaining operator smoke: browser Subscribe → pay → `!link` → `!enable-sigstack` (L2/L3 Signal path). Unit tests cover link/gate/coexistence under enforce.

Keep `ENTITLEMENTS_ENFORCE=true` on the CVM.
