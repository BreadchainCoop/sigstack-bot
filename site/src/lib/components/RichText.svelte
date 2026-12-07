<script lang="ts">
	/** Renders text where `backticked` parts are commands, shown as code. */
	let { text }: { text: string } = $props();
	const pieces = $derived(text.split('`'));
</script>

{#each pieces as piece, i (i)}{#if i % 2 === 1}<code>{piece}</code>{:else}{piece}{/if}{/each}
