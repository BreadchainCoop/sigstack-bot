# Dodo Payments catalog — Sigstack all-access packs

Payments run through [Dodo Payments](https://docs.dodopayments.com), the merchant of record: Dodo is the legal seller, handles sales tax and VAT, fraud screening and chargebacks, and processes cards through its own payment partners (Stripe among them). Sigstack only talks to Dodo.

Alpha (`bundle-all-alpha`) is code-based and has **no** Dodo product.

## SKUs

Dodo fixes the pricing model per product, so each SKU is its own product.

| plan_sku | Product | Amount | max_groups | Env var (docker/.env) |
|----------|---------|--------|------------|-----------------------|
| `all-access-3` | Sigstack · 3 groups · monthly | $10/mo | 3 | `DODO_PRODUCT_ALL_ACCESS_3` |
| `all-access-10` | Sigstack · 10 groups · monthly | $25/mo | 10 | `DODO_PRODUCT_ALL_ACCESS_10` |
| `all-access-3-yearly` | Sigstack · 3 groups · yearly | $100/yr | 3 | `DODO_PRODUCT_ALL_ACCESS_3_YEARLY` |
| `all-access-10-yearly` | Sigstack · 10 groups · yearly | $250/yr | 10 | `DODO_PRODUCT_ALL_ACCESS_10_YEARLY` |
| `lifetime-3` | Sigstack · 3 groups · lifetime (limited offer) | $299 once | 3 | `DODO_PRODUCT_LIFETIME_3` |
| `lifetime-10` | Sigstack · 10 groups · lifetime (limited offer) | $749 once | 10 | `DODO_PRODUCT_LIFETIME_10` |
| `bundle-all-alpha` | Alpha band (site) | Free | Unlimited | — |

Subscriptions bill every month or year with a 20-year term (Dodo's setting for "renews until cancelled"). Product IDs (`pdt_…`) are not secrets; `DODO_API_KEY` and `DODO_WEBHOOK_SECRET` never belong in git.

## Setup

1. **Seed the products** (test mode first):

   ```bash
   DODO_API_KEY=dodo_test_... npm run dodo:seed-catalog
   ```

   It prints the `DODO_PRODUCT_*` lines for `docker/.env` / the Phala env. Re-running reuses products with the same name. For live mode: `DODO_API_KEY=dodo_live_... npm run dodo:seed-catalog -- --live`.

2. **Add a webhook endpoint** in the Dodo dashboard (Developer → Webhooks) pointing at `https://<commerce host>/v1/webhooks/dodo`, subscribed to `payment.succeeded` and all `subscription.*` events. Put its signing secret (`whsec_…`) in `DODO_WEBHOOK_SECRET`.

3. **Set the env** for signal-commerce: `DODO_API_KEY`, `DODO_ENVIRONMENT` (`test_mode` or `live_mode`, matching the key), `DODO_WEBHOOK_SECRET`, and the product IDs. Then redeploy in place (`phala deploy --cvm-id …`; never recreate the CVM).

4. **Optional:** set the site's `PUBLIC_BILLING_PORTAL_URL` to the Dodo customer portal login (`https://customer.dodopayments.com/login/<business_id>`) so customers can manage or cancel subscriptions themselves.

## How checkout and webhooks work

- `POST /v1/checkout/sessions` (site → commerce) creates a pending entitlement with a fresh link code, then a Dodo checkout session (`POST /checkouts`) with `metadata.link_token` and `metadata.plan_sku`. The session id is also stored on the pending row.
- `payment.succeeded` marks the pending row paid (customer, subscription and payment ids), matched by `metadata.link_token` or, failing that, `checkout_session_id`. `!link` only binds a paid row. Only settled payments fire this event, so slow payment methods cannot unlock access early.
- `subscription.*` events map the subscription's `status` onto the entitlement:
  - `active` → active (until the period end if `cancel_at_next_billing_date` is set)
  - `on_hold` / `past_due` → past due with a 7-day grace period
  - `cancelled` → active until `next_billing_date`, then cancelled (customers keep the period they paid for)
  - `paused` / `expired` / `failed` → cancelled
- Lifetime is a one-time product: it has no subscription, so no later event can end it.
- Webhooks are verified with Standard Webhooks (`webhook-id`, `webhook-timestamp`, `webhook-signature`), rejected if more than 5 minutes old, and deduplicated by `webhook-id` once handled.

## Ending the lifetime offer

The lifetime plan is a limited offer. To end it:

1. Clear `DODO_PRODUCT_LIFETIME_3` and `DODO_PRODUCT_LIFETIME_10` in the CVM env and redeploy commerce. Checkout for those SKUs then returns 503.
2. Set `PUBLIC_LIFETIME_OFFER=closed` in the site's build env (Vercel or Pages) so the Plans page hides the offer.
3. Archive the two lifetime products in Dodo.

Existing lifetime customers keep access.

## Related code

- Bot `PlanSku`: `crates/signal-bot/src/entitlements_store.rs`
- Commerce: `crates/signal-commerce/src/{dodo_client,webhook,api,sku}.rs`
- Site offers: `site/src/lib/content/en.ts` (`pages.plans.paid`)
