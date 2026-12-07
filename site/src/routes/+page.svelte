<script lang="ts">
	import { getLocale } from '$lib/paraglide/runtime';
	import { getContent } from '$lib/content';
	import ChatDemo from '$lib/components/ChatDemo.svelte';
	import RichText from '$lib/components/RichText.svelte';
	import FaqList from '$lib/components/FaqList.svelte';
	import LanguageThreadsDiagram from '$lib/components/LanguageThreadsDiagram.svelte';
	import InChatDiagram from '$lib/components/InChatDiagram.svelte';
	import TranscriptionDiagram from '$lib/components/TranscriptionDiagram.svelte';
	import Button from '$lib/components/Button.svelte';
	import * as m from '$lib/paraglide/messages';
	import { onMount } from 'svelte';
	import { asset } from '$app/paths';
	import { ShieldCheck, Translate, Microphone } from 'phosphor-svelte';

	const content = $derived(getContent(getLocale()));
	const { pages, meta } = $derived(content);
	const page = $derived(pages.home);

	/** Which features' details are open, bound both ways so the reader's own toggles stick. */
	let open = $state<Record<string, boolean>>({});

	const openFromHash = (hash: string) => {
		const id = hash.slice(1);
		if (pages.features.sections.some((f) => f.id === id)) open[id] = true;
	};

	// Opening /#language-threads (from the nav, or a shared link) expands that feature's details.
	onMount(() => {
		const onHashChange = () => openFromHash(location.hash);
		// A link to the hash already in the URL fires no hashchange, so catch the click too.
		const onClick = (e: MouseEvent) => {
			const link = (e.target as Element | null)?.closest?.('a');
			if (link && link.pathname === location.pathname && link.hash) openFromHash(link.hash);
		};
		openFromHash(location.hash);
		window.addEventListener('hashchange', onHashChange);
		window.addEventListener('click', onClick);
		return () => {
			window.removeEventListener('hashchange', onHashChange);
			window.removeEventListener('click', onClick);
		};
	});
</script>

<svelte:head>
	<title>{meta.siteName} — {meta.tagline}</title>
	<meta name="description" content={meta.description} />
	<meta property="og:title" content="{meta.siteName} — {meta.tagline}" />
	<meta property="og:description" content={meta.description} />
</svelte:head>

<section class="hero">
	<div class="hero-copy">
		<h1>{page.title}</h1>
		<p class="lead">{page.lead}</p>
		<p class="not-chat">{page.notChat}</p>
		<div class="cta-row">
			<Button href="/get-started">{m.cta_start()}</Button>
			<Button href="/#features" variant="ghost">{m.nav_features()}</Button>
		</div>
	</div>
	<ChatDemo />
</section>

<ul class="trust" aria-label={content.ui.trustLabel}>
	{#each content.ui.trust as item, i (i)}
		{@const Icon = [ShieldCheck, Translate, Microphone][i]}
		<li class="panel">
			<Icon size={24} weight="bold" aria-hidden="true" />
			<span><strong>{item.title}</strong> <RichText text={item.body} /></span>
		</li>
	{/each}
</ul>

<section class="section video" id="video" aria-labelledby="video-title">
	<h2 id="video-title">{content.ui.video.title}</h2>
	<p class="lead">{content.ui.video.lead}</p>
	<video
		class="explainer"
		controls
		playsinline
		preload="none"
		width="854"
		height="480"
		poster={asset('/video/sigstack-explainer-poster.jpg')}
		aria-label={content.ui.video.label}
	>
		<source src={asset('/video/sigstack-explainer.mp4')} type="video/mp4" />
		<track
			kind="captions"
			src={asset('/video/sigstack-explainer.en.vtt')}
			srclang="en"
			label={content.ui.video.captionsLabel}
			default={getLocale() !== 'en'}
		/>
	</video>
	{#if content.ui.video.languageNote}
		<p class="video-note muted">{content.ui.video.languageNote}</p>
	{/if}
</section>

<section class="section features" id="features" aria-labelledby="features-title">
	<h2 id="features-title">{pages.features.title}</h2>
	<p class="lead">{pages.features.lead}</p>
	<div class="feature-list">
		{#each pages.features.sections as feature (feature.id)}
			<article class="feature panel" id={feature.id} aria-labelledby="{feature.id}-title">
				<h3 id="{feature.id}-title">{feature.title}</h3>
				<p class="blurb">{feature.blurb}</p>
				<details bind:open={open[feature.id]}>
					<summary>{content.ui.moreAbout.replace('{feature}', feature.title)}</summary>
					<p class="detail-lead">{feature.lead}</p>
					{#if feature.id === 'language-threads'}
						<LanguageThreadsDiagram />
					{:else if feature.id === 'in-chat'}
						<InChatDiagram />
					{:else if feature.id === 'transcription'}
						<TranscriptionDiagram />
					{/if}
				</details>
			</article>
		{/each}
	</div>
</section>

<section class="section faq" id="faq" aria-labelledby="faq-title">
	<h2 id="faq-title">{pages.faq.title}</h2>
	<p class="lead">{pages.faq.lead}</p>
	<FaqList faq={pages.faq} />
</section>

<style>
	.hero-copy h1 {
		font-size: clamp(2.2rem, 5vw, 3.6rem);
		line-height: 1.05;
		text-wrap: balance;
		max-width: 16ch;
	}

	.not-chat {
		max-width: 40rem;
		color: var(--fg);
	}

	.trust {
		list-style: none;
		margin: 0 0 var(--space-7);
		padding: 0;
		display: grid;
		gap: var(--space-4);
	}

	@media (min-width: 840px) {
		.trust {
			grid-template-columns: repeat(3, 1fr);
		}
	}

	.trust li {
		display: flex;
		gap: var(--space-3);
		align-items: flex-start;
		color: var(--muted);
	}

	.trust strong {
		color: var(--fg);
	}

	.trust :global(svg) {
		flex-shrink: 0;
		color: var(--accent-2);
		margin-top: 0.15rem;
	}

	.video {
		scroll-margin-top: calc(var(--header-height) + var(--space-4));
	}

	.explainer {
		display: block;
		width: 100%;
		height: auto;
		max-width: 960px;
		aspect-ratio: 16 / 9;
		margin-top: var(--space-5);
		border: 1px solid var(--border);
		border-radius: var(--radius-lg);
		background: #000;
	}

	.video-note {
		margin-top: var(--space-3);
		font-size: 0.9rem;
	}

	.faq {
		scroll-margin-top: calc(var(--header-height) + var(--space-4));
	}

	.feature-list {
		display: grid;
		gap: var(--space-4);
		margin-top: var(--space-5);
	}

	.feature {
		scroll-margin-top: calc(var(--header-height) + var(--space-4));
	}

	.feature h3 {
		font-size: 1.35rem;
	}

	.blurb {
		color: var(--muted);
		margin-bottom: var(--space-3);
	}

	.feature summary {
		cursor: pointer;
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		font-weight: 600;
		color: var(--accent-text);
		list-style: none;
	}

	.feature summary::-webkit-details-marker {
		display: none;
	}

	.feature summary::before {
		content: '+';
		font-size: 1.2rem;
		line-height: 1;
		color: var(--accent-2);
		transition: transform 0.15s ease;
	}

	.feature details[open] summary::before {
		transform: rotate(45deg);
	}

	.feature summary:focus-visible {
		outline: 2px solid var(--accent-2);
		outline-offset: 2px;
		border-radius: var(--radius);
	}

	.detail-lead {
		margin-top: var(--space-4);
		color: var(--fg);
		max-width: 48rem;
	}

	@media (prefers-reduced-motion: reduce) {
		.feature summary::before {
			transition: none;
		}
	}
</style>
