# Creem catalog — Sigstack all-access packs

Payments run through [Creem](https://docs.creem.io), the merchant of record: Creem is the legal seller and handles sales tax and VAT, fraud screening, chargebacks and receipts. Sigstack only talks to Creem.

Alpha (`bundle-all-alpha`) is code-based and has **no** Creem product.

## SKUs

Each SKU is its own Creem product.

| plan_sku | Product | Amount | max_groups | Env var (docker/.env) |
|----------|---------|--------|------------|-----------------------|
| `all-access-3` | Sigstack · 3 groups · monthly | $10/mo | 3 | `CREEM_PRODUCT_ALL_ACCESS_3` |
| `all-access-10` | Sigstack · 10 groups · monthly | $25/mo | 10 | `CREEM_PRODUCT_ALL_ACCESS_10` |
| `all-access-3-yearly` | Sigstack · 3 groups · yearly | $100/yr | 3 | `CREEM_PRODUCT_ALL_ACCESS_3_YEARLY` |
| `all-access-10-yearly` | Sigstack · 10 groups · yearly | $250/yr | 10 | `CREEM_PRODUCT_ALL_ACCESS_10_YEARLY` |
| `lifetime-3` | Sigstack · 3 groups · lifetime (limited offer) | $299 once | 3 | `CREEM_PRODUCT_LIFETIME_3` |
| `lifetime-10` | Sigstack · 10 groups · lifetime (limited offer) | $749 once | 10 | `CREEM_PRODUCT_LIFETIME_10` |
| `bundle-all-alpha` | Alpha band (site) | Free | Unlimited | — |

Subscriptions renew every month or year until cancelled. Product IDs (`prod_…`) are not secrets; `CREEM_API_KEY` and `CREEM_WEBHOOK_SECRET` never belong in git.

## Test and live mode

The key picks the mode: `creem_test_…` keys call `https://test-api.creem.io/v1`, live `creem_…` keys call `https://api.creem.io/v1`. Products, webhooks and secrets are separate per mode, so do the setup below once in test mode and again in live mode. `CREEM__API_BASE` overrides the host (tests only).

## Setup

1. **Seed the products** (test mode first):

   ```bash
   CREEM_API_KEY=creem_test_... npm run creem:seed-catalog
   ```

   It prints the `CREEM_PRODUCT_*` lines for `docker/.env` / the Phala env. Re-running reuses products whose `external_id` is the plan SKU (or whose name matches). For live mode: `CREEM_API_KEY=creem_... npm run creem:seed-catalog -- --live`. You can also create the products by hand in the dashboard and copy their ids.

2. **Add a webhook** in the Creem dashboard (Developers → Webhooks) pointing at `https://<commerce host>/v1/webhooks/creem`. Put its signing secret in `CREEM_WEBHOOK_SECRET`.

3. **Set the env** for signal-commerce: `CREEM_API_KEY`, `CREEM_WEBHOOK_SECRET` and the product IDs. Then redeploy in place (`phala deploy --cvm-id …`; never recreate the CVM).

4. **Optional:** set the site's `PUBLIC_BILLING_PORTAL_URL=https://creem.io/portal/login` so customers can manage or cancel subscriptions themselves.

Test purchases use card `4111 1111 1111 1111`, any future expiry and any CVC.

## How checkout and webhooks work

- `POST /v1/checkout/sessions` (site → commerce) creates a pending entitlement with a fresh link code, then a Creem checkout (`POST /v1/checkouts`) with `request_id` and `metadata.link_token` set to that code and `metadata.plan_sku`. The checkout id (`ch_…`) is also stored on the pending row. After payment Creem redirects to `/checkout/success/?code=…&plan=…` and appends its own ids.
- `checkout.completed` with `order.status == "paid"` marks the pending row paid (customer, subscription and order ids), matched by `request_id`, `metadata.link_token` or the stored checkout id. `!link` only binds a paid row, so an unpaid order cannot unlock access.
- `subscription.*` events map onto the entitlement:
  - `subscription.paid` (first payment and every renewal), `active`, `trialing` → active, no expiry
  - `scheduled_cancel` → active until `current_period_end_date` (customers keep the period they paid for)
  - `past_due` → past due with a 7-day grace period while Creem retries
  - `canceled`, `unpaid`, `paused`, and `subscription.expired` → cancelled
  - a new `product` on `subscription.update` switches the plan (upgrade or downgrade)
- A `subscription.active` or `subscription.paid` for a subscription we have not seen yet also unlocks its pending code, in case it arrives before `checkout.completed`.
- Lifetime is a one-time product: it has no subscription, so no later event can end it.
- Webhooks are verified with the `creem-signature` header (hex HMAC-SHA256 of the raw body with the webhook secret, compared in constant time) and deduplicated by event `id` once handled. Creem retries failed deliveries with the same id.

## Ending the lifetime offer

The lifetime plan is a limited offer. To end it:

1. Clear `CREEM_PRODUCT_LIFETIME_3` and `CREEM_PRODUCT_LIFETIME_10` in the CVM env and redeploy commerce. Checkout for those SKUs then returns 503.
2. Set `PUBLIC_LIFETIME_OFFER=closed` in the site's build env (Vercel or Pages) so the Plans page hides the offer.
3. Archive the two lifetime products in Creem.

Existing lifetime customers keep access.

## Agent tooling

Creem runs a hosted MCP server (docs search and test-mode API calls). In Claude Code:

```bash
claude mcp add --transport http creem https://mcp.creem.io/mcp
```

Then `/mcp` to sign in. The Creem CLI (`brew tap armitage-labs/creem && brew install creem`) can forward webhooks to a local server with `creem listen --forward-to http://localhost:8082/v1/webhooks/creem`.

## Related code

- Bot `PlanSku`: `crates/signal-bot/src/entitlements_store.rs`
- Commerce: `crates/signal-commerce/src/{creem_client,webhook,api,sku}.rs`
- Site offers: `site/src/lib/content/en.ts` (`pages.plans.paid`)
