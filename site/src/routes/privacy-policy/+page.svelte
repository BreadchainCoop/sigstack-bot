<script lang="ts">
	import { getLocale } from '$lib/paraglide/runtime';
	import { getContent } from '$lib/content';

	const { legalPrivacy: page, meta } = $derived(getContent(getLocale()));
</script>

<svelte:head>
	<title>{page.title} — {meta.siteName}</title>
</svelte:head>

<article class="policy">
	<p class="eyebrow">Updated {page.updated}</p>
	<h1>{page.title}</h1>

	{#each page.sections as section (section.title)}
		<section>
			<h2>{section.title}</h2>
			{#each [section.body ?? []].flat() as paragraph (paragraph)}
				<p>{paragraph}</p>
			{/each}
			{#if section.items}
				<ul>
					{#each section.items as item (item)}
						<li>{item}</li>
					{/each}
				</ul>
			{/if}
		</section>
	{/each}
</article>

<style>
	.policy {
		max-width: 44rem;
	}

	section {
		margin-top: var(--space-6);
	}

	ul {
		margin: 0 0 var(--space-4);
		padding-left: 1.2rem;
		display: grid;
		gap: var(--space-2);
	}

	li::marker {
		color: var(--accent-2);
	}
</style>
