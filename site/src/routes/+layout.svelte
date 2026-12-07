<script lang="ts">
	import { getLocale } from '$lib/paraglide/runtime';
	import '../app.css';
	import SiteHeader from '$lib/components/SiteHeader.svelte';
	import SiteFooter from '$lib/components/SiteFooter.svelte';
	import favicon from '$lib/assets/logo.svg';

	let { children } = $props();

	/** CJK web fonts, only on the pages that need them. */
	const CJK_FONTS: Record<string, string> = {
		zh: 'https://fonts.googleapis.com/css2?family=Noto+Sans+SC:wght@400;500;700&display=swap',
		ja: 'https://fonts.googleapis.com/css2?family=Noto+Sans+JP:wght@400;500;700&display=swap'
	};
	const cjkFont = $derived(CJK_FONTS[getLocale()]);

	/** Absolute URL: link-preview crawlers do not resolve relative paths. */
	const ogImage = 'https://breadchaincoop.github.io/sigstack-bot/sigstack/og.png';
</script>

<svelte:head>
	<link rel="icon" href={favicon} type="image/svg+xml" />
	<meta property="og:image" content={ogImage} />
	<meta property="og:image:width" content="1200" />
	<meta property="og:image:height" content="630" />
	<meta name="twitter:card" content="summary_large_image" />
	<meta name="twitter:image" content={ogImage} />
	<link rel="preconnect" href="https://fonts.googleapis.com" />
	<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="anonymous" />
	<link
		href="https://fonts.googleapis.com/css2?family=DM+Mono:wght@400;500&family=DM+Sans:ital,opsz,wght@0,9..40,400;0,9..40,500;0,9..40,600;0,9..40,700;1,9..40,400&display=swap"
		rel="stylesheet"
	/>
	{#if cjkFont}
		<link href={cjkFont} rel="stylesheet" />
	{/if}
</svelte:head>

<SiteHeader />

<main id="main" class="site-main shell">
	{@render children()}
</main>

<SiteFooter />
