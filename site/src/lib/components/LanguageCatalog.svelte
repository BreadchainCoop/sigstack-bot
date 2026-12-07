<script lang="ts">
	import { getLocale } from '$lib/paraglide/runtime';
	import { getContent } from '$lib/content';
	import RichText from './RichText.svelte';
	import {
		languageCountForFeature,
		languagesForFeature,
		LANGUAGE_FEATURE_LABELS,
		type LanguageFeature
	} from '$lib/content/languages';

	let {
		id,
		defaultFeature = 'threads'
	}: {
		id: string;
		defaultFeature?: LanguageFeature;
	} = $props();

	// Starts at the section's default; the select can then change it.
	let feature = $derived<LanguageFeature>(defaultFeature);

	const features: LanguageFeature[] = ['threads', 'inChatAuto', 'manual'];

	const filtered = $derived(languagesForFeature(feature));
	const meta = $derived(LANGUAGE_FEATURE_LABELS[feature]);
	const t = $derived(getContent(getLocale()).ui.catalog);
	/** Language names in the reader's own language, e.g. "alemán" on the Spanish site. */
	const names = $derived(new Intl.DisplayNames([getLocale()], { type: 'language' }));
	const nameOf = (code: string, fallback: string) => {
		const n = names.of(code);
		return n && n !== code ? n.charAt(0).toLocaleUpperCase(getLocale()) + n.slice(1) : fallback;
	};
	const count = $derived(languageCountForFeature(feature));
</script>

<div class="catalog" aria-labelledby="{id}-title">
	<p id="{id}-title" class="callout">
		<strong>{t.calloutTitle}</strong>
		<RichText text={t.calloutBody} />
	</p>

	<label class="filter" for="{id}-feature">
		<span class="filter-label">{t.showFor}</span>
		<select id="{id}-feature" bind:value={feature}>
			{#each features as f (f)}
				<option value={f}>{t.features[f].label}</option>
			{/each}
		</select>
	</label>

	<p class="meta">
		<span class="count">{t.count.replace('{count}', String(count))}</span>
		· <RichText text={t.features[feature].hint} />
		· {t.inSignal} <code>{meta.botCommand}</code>
	</p>

	<ul class="list" aria-label={t.listLabel.replace('{feature}', t.features[feature].label)}>
		{#each filtered as lang (lang.code)}
			<li>{lang.flag} {lang.code} — {nameOf(lang.code, lang.name)}</li>
		{/each}
	</ul>
</div>

<style>
	.catalog {
		margin-top: var(--space-4);
		padding: var(--space-4);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		background: var(--surface);
	}

	.callout {
		margin: 0 0 var(--space-3);
		font-size: 0.95rem;
		color: var(--muted);
		line-height: 1.5;
	}

	.callout strong {
		color: var(--fg);
	}

	.filter {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		margin-bottom: var(--space-2);
	}

	.filter-label {
		font-size: 0.875rem;
		font-weight: 600;
		color: var(--fg);
	}

	select {
		font: inherit;
		padding: 0.35rem 0.6rem;
		border: 1px solid var(--border);
		border-radius: var(--radius);
		background: var(--bg);
		color: var(--fg);
	}

	.meta {
		margin: 0 0 var(--space-3);
		font-size: 0.875rem;
		color: var(--muted);
	}

	.count {
		font-weight: 600;
		color: var(--fg);
	}

	code {
		font-size: 0.9em;
		color: var(--fg);
	}

	.list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
		gap: var(--space-1) var(--space-3);
		font-size: 0.875rem;
		color: var(--fg);
	}
</style>
