<script lang="ts">
	import { env } from '$env/dynamic/public';
	import { getLocale } from '$lib/paraglide/runtime';
	import { getContent } from '$lib/content';
	import { commerceApiBase, createCheckoutSession } from '$lib/commerceCheckout';
	import Button from '$lib/components/Button.svelte';
	import * as m from '$lib/paraglide/messages';
	import { localHref } from '$lib/localHref';

	const { pages, meta } = $derived(getContent(getLocale()));
	const page = $derived(pages.plans);

	let loadingSku = $state<string | null>(null);
	let billing = $state<'monthly' | 'yearly'>('monthly');
	const offers = $derived(billing === 'yearly' ? page.paid.yearlyOffers : page.paid.offers);
	/** The lifetime plan is a limited offer: set PUBLIC_LIFETIME_OFFER=closed to take it off the page. */
	const lifetimeOpen = $derived(env.PUBLIC_LIFETIME_OFFER !== 'closed');
	let checkoutError = $state<string | null>(null);

	async function startCheckout(planSku: string) {
		checkoutError = null;
		const base = commerceApiBase(env.PUBLIC_COMMERCE_API_BASE_URL);
		if (!base) {
			checkoutError = page.paid.checkoutNotConfigured;
			return;
		}

		loadingSku = planSku;
		const result = await createCheckoutSession(base, planSku);
		loadingSku = null;

		if (!result.ok) {
			checkoutError = result.error || page.paid.checkoutFailed;
			return;
		}

		window.location.assign(result.url);
	}
</script>

<svelte:head>
	<title>{page.title} — {meta.siteName}</title>
	<meta name="description" content={page.lead} />
</svelte:head>

<section class="page-stub plans-hero">
	<h1>{page.title}</h1>
	<p class="lead">{page.lead}</p>
</section>

<section class="section alpha-band panel" aria-labelledby="alpha-band-heading">
	<p class="eyebrow accent-eyebrow">{page.alphaBand.eyebrow}</p>
	<h2 id="alpha-band-heading">{page.alphaBand.title}</h2>
	<p class="lead alpha-lead">{page.alphaBand.lead}</p>
	<Button href="/alpha">{page.alphaBand.ctaLabel}</Button>
</section>

<section class="section paid" aria-labelledby="paid-heading">
	<p class="eyebrow accent-eyebrow">{page.paid.eyebrow}</p>
	<h2 id="paid-heading">{page.paid.title}</h2>
	<p class="lead">{page.paid.lead}</p>
	<p class="paid-note muted">{page.paid.note}</p>
	<div class="billing" role="group" aria-label={page.paid.billing.label}>
		<button type="button" aria-pressed={billing === 'monthly'} onclick={() => (billing = 'monthly')}
			>{page.paid.billing.monthly}</button
		>
		<button type="button" aria-pressed={billing === 'yearly'} onclick={() => (billing = 'yearly')}
			>{page.paid.billing.yearly}
			<span class="saving">{page.paid.billing.yearlyNote}</span></button
		>
	</div>
	<div class="offer-grid paid-grid">
		{#each offers as offer, i (offer.id)}
			<article class="panel offer" class:featured={offer.featured} style="--offer-i: {i}">
				<p class="eyebrow scope">{offer.badge}</p>
				<h3>{offer.name}</h3>
				<p class="offer-blurb">{offer.blurb}</p>
				<p class="price">
					<span class="amount">{offer.priceLabel}</span>{#if offer.period}<span class="period"
							>{offer.period}</span
						>{/if}
				</p>
				<Button disabled={loadingSku !== null} onclick={() => startCheckout(offer.id)}>
					{loadingSku === offer.id ? page.paid.ctaLoadingLabel : offer.ctaLabel}
				</Button>
			</article>
		{/each}
	</div>
	<p class="refund-summary muted">
		{page.paid.refundSummary}
		<a href={localHref('/refund-policy')}>{page.paid.refundLinkLabel}</a>
	</p>
	{#if checkoutError}
		<p class="checkout-error" role="alert">{checkoutError}</p>
	{/if}
</section>

{#if lifetimeOpen}
	<section class="section lifetime panel" aria-labelledby="lifetime-heading">
		<p class="limited-badge">{page.lifetime.eyebrow}</p>
		<h2 id="lifetime-heading">{page.lifetime.title}</h2>
		<p class="lead">{page.lifetime.lead}</p>
		<div class="offer-grid paid-grid">
			{#each page.lifetime.offers as offer, i (offer.id)}
				<article class="panel offer" class:featured={offer.featured} style="--offer-i: {i}">
					<p class="eyebrow scope">{offer.badge}</p>
					<h3>{offer.name}</h3>
					<p class="offer-blurb">{offer.blurb}</p>
					<p class="price">
						<span class="amount">{offer.priceLabel}</span><span class="period">{offer.period}</span>
					</p>
					<Button disabled={loadingSku !== null} onclick={() => startCheckout(offer.id)}>
						{loadingSku === offer.id ? page.paid.ctaLoadingLabel : offer.ctaLabel}
					</Button>
				</article>
			{/each}
		</div>
		<p class="lifetime-terms muted">
			{page.lifetime.terms}
			<a href={localHref('/refund-policy')}>{page.paid.refundLinkLabel}</a>
		</p>
	</section>
{/if}

<p class="footnote muted">{page.footnote}</p>

<div class="cta-row plans-cta">
	<Button href="/get-started">{m.cta_start()}</Button>
	<Button href="/#features" variant="ghost">{m.nav_features()}</Button>
</div>

<style>
	.plans-hero {
		padding-bottom: var(--space-6);
		border-bottom: 1px solid var(--border);
		margin-bottom: 0;
	}

	.alpha-band {
		margin: var(--space-6) 0 0;
		border-color: var(--accent);
		box-shadow: 0 4px 0 color-mix(in srgb, var(--accent) 25%, transparent);
	}

	.alpha-band h2 {
		margin: 0 0 var(--space-3);
		font-size: clamp(1.35rem, 2.5vw, 1.75rem);
	}

	.alpha-lead {
		margin-bottom: var(--space-4);
		max-width: 40rem;
	}

	.accent-eyebrow {
		color: var(--accent-text);
	}

	.paid {
		animation: paid-in 0.55s ease-out both;
	}

	.paid-note {
		max-width: 40rem;
		margin-bottom: var(--space-5);
		font-size: 0.95rem;
	}

	.offer-grid {
		display: grid;
		gap: var(--space-4);
	}

	@media (min-width: 640px) {
		.paid-grid {
			grid-template-columns: repeat(2, 1fr);
		}
	}

	.offer {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		animation: offer-in 0.45s ease-out both;
		animation-delay: calc(var(--offer-i, 0) * 60ms);
	}

	.offer.featured {
		border-color: var(--accent);
		box-shadow: 0 4px 0 color-mix(in srgb, var(--accent) 25%, transparent);
	}

	.offer .scope {
		margin-bottom: var(--space-2);
	}

	.offer-blurb {
		color: var(--muted);
		flex: 1;
		margin-bottom: var(--space-4);
	}

	.price {
		margin: 0 0 var(--space-4);
		line-height: 1;
	}

	.amount {
		font-size: clamp(1.75rem, 3vw, 2.25rem);
		font-weight: 700;
		letter-spacing: -0.03em;
		color: var(--fg);
	}

	.period {
		font-size: 1rem;
		font-weight: 500;
		color: var(--muted);
		margin-left: 0.15rem;
	}

	.billing {
		display: inline-flex;
		gap: var(--space-1);
		padding: var(--space-1);
		margin-bottom: var(--space-5);
		border: 1px solid var(--border);
		border-radius: 999px;
		background: var(--surface);
	}

	.billing button {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		padding: 0.45rem 1rem;
		border: 0;
		border-radius: 999px;
		background: transparent;
		color: var(--muted);
		font: inherit;
		font-weight: 600;
		cursor: pointer;
	}

	.billing button[aria-pressed='true'] {
		background: var(--accent-strong);
		color: var(--on-accent);
	}

	.billing button:focus-visible {
		outline: 2px solid var(--accent-2);
		outline-offset: 2px;
	}

	.saving {
		font-size: 0.75rem;
		font-weight: 700;
		padding: 0.1rem 0.5rem;
		border-radius: 999px;
		background: color-mix(in srgb, var(--brand-aqua) 22%, transparent);
		color: var(--fg);
	}

	.refund-summary,
	.lifetime-terms {
		max-width: 44rem;
		margin: var(--space-4) 0 0;
		font-size: 0.95rem;
	}

	.lifetime {
		margin-top: var(--space-6);
		border-color: color-mix(in srgb, var(--brand-aqua) 55%, var(--border));
	}

	.lifetime h2 {
		margin: 0 0 var(--space-3);
	}

	.limited-badge {
		display: inline-block;
		margin: 0 0 var(--space-3);
		padding: 0.2rem 0.7rem;
		border-radius: 999px;
		background: var(--accent-2-strong);
		color: #ffffff;
		font-size: 0.8rem;
		font-weight: 700;
		letter-spacing: 0.06em;
		text-transform: uppercase;
	}

	.checkout-error {
		margin: var(--space-4) 0 0;
		max-width: 40rem;
		color: #b42318;
		font-size: 0.95rem;
	}

	.footnote {
		max-width: 40rem;
		margin: var(--space-6) 0 0;
		font-size: 0.95rem;
	}

	.plans-cta {
		margin-top: var(--space-6);
		margin-bottom: var(--space-4);
	}

	@keyframes paid-in {
		from {
			opacity: 0;
			transform: translateY(0.5rem);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	@keyframes offer-in {
		from {
			opacity: 0;
			transform: translateY(0.35rem);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.paid,
		.offer {
			animation: none;
		}
	}
</style>
