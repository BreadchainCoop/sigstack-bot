<script lang="ts">
	import type { SiteContent } from '$lib/content/types';

	let { faq }: { faq: SiteContent['pages']['faq'] } = $props();

	/** Split an answer on backticks: odd pieces are commands, shown as code. */
	const pieces = (text: string) => text.split('`');

	/** FAQPage structured data, so search engines can show these answers directly. */
	const jsonLd = $derived(
		JSON.stringify({
			'@context': 'https://schema.org',
			'@type': 'FAQPage',
			mainEntity: faq.groups.flatMap((g) =>
				g.items.map((item) => ({
					'@type': 'Question',
					name: item.q,
					acceptedAnswer: { '@type': 'Answer', text: item.a.join(' ').replaceAll('`', '') }
				}))
			)
		}).replaceAll('<', '\\u003c')
	);
	// Split the closing tag so it does not end this component's own script block.
	const jsonLdTag = $derived('<script type="application/ld+json">' + jsonLd + '</' + 'script>');
</script>

<svelte:head>
	<!-- eslint-disable-next-line svelte/no-at-html-tags -- JSON built from our own content, with < escaped -->
	{@html jsonLdTag}
</svelte:head>

{#each faq.groups as group (group.id)}
	<div class="faq-group" role="group" aria-labelledby="faq-{group.id}-title">
		<h3 id="faq-{group.id}-title">{group.title}</h3>
		<div class="items">
			{#each group.items as item (item.q)}
				<details>
					<summary>{item.q}</summary>
					<div class="answer">
						{#each item.a as paragraph (paragraph)}
							<p>
								{#each pieces(paragraph) as piece, i (i)}
									{#if i % 2 === 1}<code>{piece}</code>{:else}{piece}{/if}
								{/each}
							</p>
						{/each}
					</div>
				</details>
			{/each}
		</div>
	</div>
{/each}

<style>
	.faq-group {
		max-width: 48rem;
		margin-top: var(--space-6);
	}

	.faq-group h3 {
		margin-bottom: var(--space-3);
	}

	.items {
		display: grid;
		gap: var(--space-3);
	}

	details {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		transition: border-color 0.15s ease;
	}

	details[open] {
		border-color: color-mix(in srgb, var(--accent) 55%, var(--border));
	}

	summary {
		cursor: pointer;
		list-style: none;
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-4) var(--space-5);
		font-weight: 600;
		color: var(--fg);
	}

	summary::-webkit-details-marker {
		display: none;
	}

	summary::after {
		content: '+';
		flex: none;
		font-size: 1.4rem;
		line-height: 1;
		color: var(--accent-2);
		transition: transform 0.15s ease;
	}

	details[open] summary::after {
		transform: rotate(45deg);
	}

	summary:focus-visible {
		outline: 2px solid var(--accent-2);
		outline-offset: 2px;
		border-radius: var(--radius);
	}

	.answer {
		padding: 0 var(--space-5) var(--space-2);
		color: var(--muted);
	}

	@media (prefers-reduced-motion: reduce) {
		details,
		summary::after {
			transition: none;
		}
	}
</style>
