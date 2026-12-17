# Sigstack site

Educational / marketing site for Sigstack.

**Stack:** SvelteKit (static) + Paraglide + Vitest + Playwright  
**Languages:** English at `/`, Spanish at `/es/`, French at `/fr/`, each prerendered as its own page. Page copy lives in `src/lib/content/{en,es,fr}.ts` and `src/lib/content/diagrams/{en,es,fr}.ts`; short interface labels in `messages/{en,es,fr}.json`. Link to internal pages with `localHref()` from `$lib/localHref` so links stay in the reader's language. A new page needs adding to the `pages` list in `vite.config.ts` so its Spanish and French copies are built.  
**Host:** GitHub Pages at `https://breadchaincoop.github.io/sigstack-bot/sigstack/`  
**Design:** Small token system in `src/app.css` built on the Sigstack mark (`docs/brand/`): brand blue `#3a76f0` and aqua `#0fa3b1`, DM Sans and DM Mono, dark-first with a dotted ground. The home hero's chat (`ChatDemo.svelte`) reuses the sample group from the explainer video. The home page holds everything: hero, Features (`#features`, one expandable section per feature) and the FAQ (`#faq`). The nav Features dropdown links to `/#in-chat`, `/#language-threads` and `/#transcription`, and arriving on one opens its section.

## Local

```bash
cd site
npm install
npm run dev
```

Production base path defaults to `/sigstack-bot/sigstack`. For root-local preview:

```bash
BASE_PATH= npm run build && BASE_PATH= npm run preview
```

## Commerce landings

Static post-checkout and alpha routes (no checkout API required yet):

| Route                | Purpose                                                                                                                       |
| -------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `/checkout/success/` | After Stripe Checkout — show `!link` from `?code=` and plan from `?plan=`                                                     |
| `/checkout/cancel/`  | Canceled checkout — return to Plans                                                                                           |
| `/alpha/`            | Alpha explainer + inline code → Signal `!link` instructions (no post-submit navigation; `?code=` still hydrates shared links) |

Expected Stripe redirect shapes:

```text
…/checkout/success/?code=<link_token>&plan=<plan_sku>
…/checkout/cancel/
```

Optional public env (GitHub Pages-safe; never put secret keys here):

| Variable                       | Effect                                                                                                                                                                                                                                                                           |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `PUBLIC_STRIPE_PORTAL_URL`     | Success page “Manage billing” link; if unset, shows “coming soon” stub                                                                                                                                                                                                           |
| `PUBLIC_SIGNAL_USERNAME`       | **Required for production builds.** The bot's Signal username (e.g. `sigstack.99`). Without a share token, alpha / checkout success say “search for <username>” instead of showing the button. `scripts/check-public-env.mjs` fails the Pages and Vercel builds when it is empty |
| `PUBLIC_SIGNAL_USERNAME_TOKEN` | Optional. Alpha / checkout success “Message Sigstack” button — token only; site builds `signal.me/#eu/<token>` (never put the bot E.164 or a full URL here; `#` breaks unquoted `.env`)                                                                                          |
| `PUBLIC_COMMERCE_API_BASE_URL` | Plans paid Subscribe CTAs → `POST {base}/v1/checkout/sessions` (no trailing slash). Local: `http://localhost:8082`. Prod: Phala `:8082` public host. If unset, Subscribe shows a configure error.                                                                                |

Set via `site/.env` (gitignored; copy from [`.env.example`](.env.example)) or the GitHub Actions variable for Pages. Without the token, pages fall back to the username; with neither (local dev only), generic copy. After the bot claims or re-claims its username, paste the logged `username_token` (or second line of `!bot-username`) into env / the Actions var and redeploy Pages — do not commit real tokens. TEE capture: [DEVELOPMENT.md — Signal username → site Message button](../.agents/docs/DEVELOPMENT.md#signal-username-site-message-button).

## Scripts

| Script              | Purpose                   |
| ------------------- | ------------------------- |
| `npm run check`     | `svelte-check`            |
| `npm run test:unit` | Vitest (unit + component) |
| `npm run test:e2e`  | Playwright smoke + axe    |
| `npm run build`     | Static build → `build/`   |

## Enable GitHub Pages

1. Repo **Settings → Pages → Build and deployment → Source: GitHub Actions**
2. Merge to `main` (or run **Pages** workflow manually)
3. Site URL: https://breadchaincoop.github.io/sigstack-bot/sigstack/

Legacy `web/` (Private AI) is unrelated — do not use it as the product storefront.
