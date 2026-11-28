<script lang="ts">
	let { size = 28 }: { size?: number } = $props();
</script>

<svg
	class="logo"
	xmlns="http://www.w3.org/2000/svg"
	viewBox="0 0 64 64"
	width={size}
	height={size}
	aria-hidden="true"
	focusable="false"
>
	<path
		d="M52 12H24a10 10 0 0 0 0 20h2"
		fill="none"
		stroke="#3a76f0"
		stroke-width="9"
		stroke-linecap="round"
		stroke-linejoin="round"
	/>
	<path
		d="M38 32h2a10 10 0 0 1 0 20H12"
		fill="none"
		stroke="#0fa3b1"
		stroke-width="9"
		stroke-linecap="round"
		stroke-linejoin="round"
	/>
</svg>

<style>
	.logo {
		flex-shrink: 0;
		display: block;
	}
</style>
