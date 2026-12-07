# Stripe catalog — Sigstack all-access packs

Paid catalog: one Product with **monthly** and **yearly** subscription Prices, plus **one-time** Prices for the limited lifetime offer. Alpha (`bundle-all-alpha`) is code-based and has **no** Stripe Product.

Checkout / webhooks map `plan_sku` → Price ID. Price IDs are not secrets; `STRIPE_SECRET_KEY` never belongs in git.

## SKUs

| plan_sku | Site offer | Amount | max_groups | Who is covered |
|----------|------------|--------|------------|----------------|
| `all-access-3` | All-access · 3 groups | $10/mo | 3 | All members in each enabled Signal group |
| `all-access-10` | All-access · 10 groups | $25/mo | 10 | Same |
| `all-access-3-yearly` | All-access · 3 groups · Yearly | $100/yr | 3 | Same |
| `all-access-10-yearly` | All-access · 10 groups · Yearly | $250/yr | 10 | Same |
| `lifetime-3` | Lifetime · 3 groups (limited offer) | $299 once | 3 | Same |
| `lifetime-10` | Lifetime · 10 groups (limited offer) | $749 once | 10 | Same |
| `bundle-all-alpha` | Alpha band (site) | Free | Unlimited | Same (redeem + `!link`) |

## Modeling

- **Single Price per SKU** (not multi-item Subscription line items).
- One Product: **Sigstack All-Access**; recurring monthly and yearly Prices, and one-time Prices for lifetime.
- Price metadata (set by seed script):
  - `plan_sku` — one of the SKUs above
  - `max_groups` — `3` \| `10`
  - `scope` — `group`
- Price `lookup_key`: `all-access-{3,10}-monthly`, `all-access-{3,10}-yearly`, `lifetime-{3,10}-once` (idempotent re-seed).
- Lifetime SKUs check out in Stripe's one-time `payment` mode. `checkout.session.completed` activates them with no expiry, and no subscription events ever end them.

## Ending the lifetime offer

The lifetime plan is a limited offer. To end it:

1. Clear `STRIPE_PRICE_LIFETIME_3` and `STRIPE_PRICE_LIFETIME_10` in the CVM env and redeploy commerce. Checkout for those SKUs then returns 503.
2. Set `PUBLIC_LIFETIME_OFFER=closed` in the site's build env (Vercel or Pages) so the Plans page hides the offer.
3. Archive the two one-time Prices in Stripe.

Existing lifetime customers keep access.

## Seed (test mode)

Requires a **test** secret key (`sk_test_…`):

```bash
STRIPE_SECRET_KEY=sk_test_... node scripts/stripe-seed-catalog.mjs
# after a successful run, persist IDs into this file:
STRIPE_SECRET_KEY=sk_test_... node scripts/stripe-seed-catalog.mjs --write-docs
```

Refuse live keys in the script. Duplicate live catalog later with a live key + a separate live section if needed.

<!-- stripe-catalog:generated:start -->
## Test catalog (seeded)

Product: **Sigstack All-Access** (`prod_VLrFdkiQzlcrpp`)

| plan_sku | lookup_key | amount | max_groups | Price ID (test) |
|----------|------------|--------|------------|-----------------|
| `all-access-3` | `all-access-3-monthly` | $10/mo | 3 | `price_1UL9WmKDFZS5PEar2Y7pyhN0` |
| `all-access-10` | `all-access-10-monthly` | $25/mo | 10 | `price_1UL9WmKDFZS5PEarCbTlmIyn` |

Env placeholders for checkout (IDs are public; secret key stays out of git):

```bash
STRIPE_PRICE_ALL_ACCESS_3=price_1UL9WmKDFZS5PEar2Y7pyhN0
STRIPE_PRICE_ALL_ACCESS_10=price_1UL9WmKDFZS5PEarCbTlmIyn
```

<!-- stripe-catalog:generated:end -->

## Related code

- Bot `PlanSku`: `crates/signal-bot/src/entitlements_store.rs` (`AllAccess3`, `AllAccess10`, `BundleAllAlpha`)
- Site offers: `site/src/lib/content/en.ts` (`pages.plans.paid.offers`)
