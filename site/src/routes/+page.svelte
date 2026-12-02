<script lang="ts">
	import { getLocale } from '$lib/paraglide/runtime';
	import { getContent } from '$lib/content';
	import PathChooser from '$lib/components/PathChooser.svelte';
	import ChatDemo from '$lib/components/ChatDemo.svelte';
	import LanguageThreadsDiagram from '$lib/components/LanguageThreadsDiagram.svelte';
	import InChatDiagram from '$lib/components/InChatDiagram.svelte';
	import TranscriptionDiagram from '$lib/components/TranscriptionDiagram.svelte';
	import Button from '$lib/components/Button.svelte';
	import * as m from '$lib/paraglide/messages';
	import { ShieldCheck, Translate, Microphone } from 'phosphor-svelte';

	const content = $derived(getContent(getLocale()));
	const { pages, meta } = $derived(content);
	const page = $derived(pages.home);

	let selectedId = $state('in-chat');

	const selectedPath = $derived(page.paths.find((p) => p.id === selectedId) ?? page.paths[0]);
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
			<Button href="/features" variant="ghost">{m.nav_features()}</Button>
		</div>
	</div>
	<ChatDemo />
</section>

<ul class="trust" aria-label="What Sigstack does">
	<li class="panel">
		<ShieldCheck size={24} weight="bold" aria-hidden="true" />
		<span
			><strong>Private by hardware.</strong> Runs in a trusted execution environment. Check it with
			<code>!verify</code>.</span
		>
	</li>
	<li class="panel">
		<Translate size={24} weight="bold" aria-hidden="true" />
		<span
			><strong>Translation your way.</strong> Quote-replies in one chat, or a thread for each language.</span
		>
	</li>
	<li class="panel">
		<Microphone size={24} weight="bold" aria-hidden="true" />
		<span
			><strong>Voice messages to text.</strong> A transcript under each note, in the same group.</span
		>
	</li>
</ul>

<PathChooser heading={page.pathsHeading} paths={page.paths} bind:selectedId />

<section class="section teaser" aria-live="polite">
	{#if selectedPath}
		<h2>{selectedPath.teaserHeading}</h2>
		<p class="lead">{selectedPath.teaserLead}</p>
		{#if selectedPath.id === 'in-chat'}
			<InChatDiagram />
		{:else if selectedPath.id === 'transcription'}
			<TranscriptionDiagram />
		{:else}
			<LanguageThreadsDiagram />
		{/if}
	{/if}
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

	.teaser {
		padding-top: var(--space-8);
		border-top: none;
	}
</style>
