<script lang="ts">
	import { localHref } from '$lib/localHref';
	import { page } from '$app/state';
	import { locales, getLocale, localizeHref } from '$lib/paraglide/runtime';
	import * as m from '$lib/paraglide/messages';
	import { List, X, Sun, Moon, CaretDown, Translate } from 'phosphor-svelte';
	import { onMount } from 'svelte';
	import { toggleTheme, type Theme } from '$lib/theme';
	import Logo from './Logo.svelte';

	let open = $state(false);
	let featuresOpen = $state(false);
	let langOpen = $state(false);
	let theme = $state<Theme>('dark');

	const homeBase = $derived(localHref('/'));
	const privacyHref = $derived(localHref('/privacy'));
	const plansHref = $derived(localHref('/plans'));

	const featureItems = $derived([
		{ hash: 'in-chat', label: m.nav_in_chat() },
		{ hash: 'language-threads', label: m.nav_threads() },
		{ hash: 'transcription', label: m.nav_transcription() }
	]);

	/** The current page's route, e.g. `/privacy`, the same in every language. */
	/** Each language named in itself, so a reader can always find their own. */
	const LANGUAGE_NAMES: Record<(typeof locales)[number], string> = {
		en: 'English',
		es: 'Español',
		fr: 'Français',
		zh: '中文',
		ja: '日本語'
	};

	const routeId = $derived(page.route.id ?? '');
	const themeLabel = $derived(theme === 'dark' ? m.theme_to_light() : m.theme_to_dark());

	onMount(() => {
		const current = document.documentElement.dataset.theme;
		theme = current === 'dark' ? 'dark' : 'light';
	});

	function close() {
		open = false;
		featuresOpen = false;
		langOpen = false;
	}

	function onToggleTheme() {
		theme = toggleTheme();
	}
</script>

<svelte:window
	onclick={(e) => {
		const el = e.target as Element | null;
		if (el && !el.closest?.('.features-menu')) featuresOpen = false;
		if (el && !el.closest?.('.lang-menu')) langOpen = false;
	}}
	onkeydown={(e) => {
		if (e.key === 'Escape') {
			featuresOpen = false;
			langOpen = false;
		}
	}}
/>

<a class="skip-link" href="#main">{m.skip_to_content()}</a>

<header class="header">
	<div class="shell bar">
		<a class="brand" href={homeBase} onclick={close}><Logo size={28} /><span>Sigstack</span></a>

		<button
			type="button"
			class="menu-toggle"
			aria-expanded={open}
			aria-controls="site-nav"
			onclick={() => (open = !open)}
		>
			{#if open}
				<X size={24} aria-hidden="true" />
				<span class="sr-only">{m.menu_close()}</span>
			{:else}
				<List size={24} aria-hidden="true" />
				<span class="sr-only">{m.menu_open()}</span>
			{/if}
		</button>

		<nav id="site-nav" class="nav" class:open aria-label="Primary">
			<ul>
				<li class="features-menu">
					<div class="features-wrap">
						<div class="features-trigger">
							<a class="features-link" href="{homeBase}#features" onclick={close}
								>{m.nav_features()}</a
							>
							<button
								type="button"
								class="features-caret"
								aria-expanded={featuresOpen}
								aria-controls="features-dropdown"
								aria-label={m.nav_features_menu()}
								onclick={(e) => {
									e.stopPropagation();
									featuresOpen = !featuresOpen;
								}}
							>
								<CaretDown size={14} aria-hidden="true" />
							</button>
						</div>

						<ul
							id="features-dropdown"
							class="nav-dropdown features-panel"
							class:show={featuresOpen}
							role="list"
						>
							{#each featureItems as item (item.hash)}
								<li>
									<a href="{homeBase}#{item.hash}" onclick={close}>{item.label}</a>
								</li>
							{/each}
						</ul>

						<ul class="features-mobile">
							{#each featureItems as item (item.hash)}
								<li>
									<a href="{homeBase}#{item.hash}" onclick={close}>{item.label}</a>
								</li>
							{/each}
						</ul>
					</div>
				</li>

				<li>
					<a
						href={privacyHref}
						aria-current={routeId === '/privacy' ? 'page' : undefined}
						onclick={close}>{m.nav_privacy()}</a
					>
				</li>
				<li>
					<a href="{homeBase}#faq" onclick={close}>{m.nav_faq()}</a>
				</li>
				<li>
					<a
						href={plansHref}
						aria-current={routeId === '/plans' ? 'page' : undefined}
						onclick={close}>{m.nav_plans()}</a
					>
				</li>
			</ul>

			<div class="controls">
				<button
					type="button"
					class="icon-btn"
					aria-label={themeLabel}
					aria-pressed={theme === 'dark'}
					onclick={onToggleTheme}
				>
					{#if theme === 'dark'}
						<Sun size={20} aria-hidden="true" />
					{:else}
						<Moon size={20} aria-hidden="true" />
					{/if}
				</button>

				<div class="lang-menu">
					<div class="lang-wrap">
						<button
							type="button"
							class="icon-btn"
							aria-label={m.lang_label()}
							aria-expanded={langOpen}
							aria-controls="lang-dropdown"
							onclick={(e) => {
								e.stopPropagation();
								langOpen = !langOpen;
								featuresOpen = false;
							}}
						>
							<Translate size={20} aria-hidden="true" />
						</button>

						<ul
							id="lang-dropdown"
							class="nav-dropdown lang-panel"
							class:show={langOpen}
							role="list"
						>
							{#each locales as locale (locale)}
								<li>
									<a
										class="lang-option"
										href={localizeHref(page.url.pathname, { locale })}
										hreflang={locale}
										lang={locale}
										data-sveltekit-reload
										aria-current={getLocale() === locale ? 'true' : undefined}
										onclick={close}>{LANGUAGE_NAMES[locale]}</a
									>
								</li>
							{/each}
						</ul>
					</div>
				</div>
			</div>
		</nav>
	</div>
</header>

<style>
	.header {
		position: sticky;
		top: 0;
		z-index: 40;
		background: color-mix(in srgb, var(--surface) 88%, transparent);
		backdrop-filter: blur(10px);
		border-bottom: 1px solid var(--border);
		min-height: var(--header-height);
	}

	.bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-4);
		min-height: var(--header-height);
	}

	.brand {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		font-family: var(--font-sans);
		font-weight: 700;
		font-size: 1.2rem;
		color: var(--fg);
		text-decoration: none;
		letter-spacing: -0.03em;
	}

	.brand:hover {
		color: var(--accent-text);
	}

	.menu-toggle {
		display: inline-flex;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 0.35rem;
		color: var(--fg);
		cursor: pointer;
	}

	.nav {
		display: none;
		position: absolute;
		inset-inline: 0;
		top: var(--header-height);
		background: var(--surface);
		border-bottom: 1px solid var(--border);
		padding: var(--space-4) 1rem var(--space-5);
		max-height: calc(100dvh - var(--header-height));
		overflow-y: auto;
	}

	.nav.open {
		display: block;
	}

	.nav > ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-2);
	}

	.nav a {
		color: var(--fg);
		text-decoration: none;
		font-weight: 600;
		font-size: 0.95rem;
	}

	.nav a:hover {
		color: var(--accent-text);
	}

	.nav a[aria-current='page'] {
		color: var(--fg);
		box-shadow: inset 0 -2px 0 var(--accent);
	}

	.features-menu {
		position: relative;
		display: flex;
		align-items: center;
	}

	.features-wrap {
		position: relative;
		display: flex;
		align-items: center;
	}

	.features-trigger {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		line-height: 1.2;
	}

	.features-link {
		line-height: inherit;
	}

	.features-caret {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		background: transparent;
		border: 0;
		padding: 0;
		width: 1rem;
		height: 1rem;
		color: var(--muted);
		cursor: pointer;
		line-height: 0;
	}

	.features-caret:hover,
	.features-caret[aria-expanded='true'] {
		color: var(--accent-text);
	}

	.features-panel {
		display: none;
		list-style: none;
		margin: var(--space-2) 0 0;
		gap: 0.15rem;
	}

	.features-panel.show {
		display: grid;
	}

	.features-panel a {
		display: block;
		padding: var(--space-2) var(--space-3);
		border-radius: calc(var(--radius) - 2px);
		font-weight: 500;
	}

	.features-panel a:hover {
		background: color-mix(in srgb, var(--accent) 12%, transparent);
	}

	/* Mobile drawer: always list feature anchors; hide desktop panel + caret */
	.features-panel {
		display: none !important;
	}

	.features-caret {
		display: none;
	}

	.features-mobile {
		list-style: none;
		margin: var(--space-2) 0 0;
		padding: 0 0 0 var(--space-4);
		display: grid;
		gap: var(--space-2);
	}

	.features-mobile a {
		font-weight: 500;
		font-size: 0.9rem;
		color: var(--muted);
	}

	.controls {
		display: flex;
		align-items: center;
		gap: var(--space-4);
		margin-top: var(--space-4);
		padding-top: var(--space-3);
		border-top: 1px solid var(--border);
	}

	.icon-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 2.25rem;
		height: 2.25rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 0;
		color: var(--fg);
		cursor: pointer;
	}

	.icon-btn:hover,
	.icon-btn[aria-expanded='true'] {
		color: var(--accent-text);
		border-color: var(--accent);
	}

	.lang-menu {
		position: relative;
	}

	.lang-wrap {
		position: relative;
	}

	.lang-panel {
		display: none;
		list-style: none;
		margin: var(--space-2) 0 0;
		gap: 0.15rem;
		min-width: 5.5rem;
	}

	.lang-panel.show {
		display: grid;
	}

	.lang-option {
		display: block;
		width: 100%;
		text-align: left;
		padding: var(--space-2) var(--space-3);
		border: 0;
		border-radius: calc(var(--radius) - 2px);
		background: transparent;
		color: var(--fg);
		font-family: inherit;
		font-weight: 600;
		font-size: 0.9rem;
		text-decoration: none;
		cursor: pointer;
	}

	.lang-option:hover {
		background: color-mix(in srgb, var(--accent) 12%, transparent);
		color: var(--accent-text);
	}

	.lang-option[aria-current='true'] {
		color: var(--fg);
		box-shadow: inset 3px 0 0 var(--accent);
	}

	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		margin: -1px;
		overflow: hidden;
		clip: rect(0, 0, 0, 0);
		border: 0;
	}

	/* Sync with --bp-lg (980px) in app.css */
	@media (min-width: 980px) {
		.menu-toggle {
			display: none;
		}

		.nav {
			display: flex;
			position: static;
			align-items: center;
			gap: var(--space-5);
			background: transparent;
			border: 0;
			padding: 0;
			max-height: none;
			overflow: visible;
		}

		.nav > ul {
			display: flex;
			flex-wrap: wrap;
			align-items: center;
			gap: var(--space-4);
			justify-content: flex-end;
		}

		.features-caret {
			display: inline-flex;
		}

		/* Absolute bridge — keeps hover path without shifting tab baseline */
		.features-wrap::after {
			content: '';
			position: absolute;
			inset-inline: 0;
			top: 100%;
			height: 0.5rem;
		}

		.features-panel {
			position: absolute;
			top: calc(100% + 0.5rem);
			left: 0;
			z-index: 50;
			margin: 0;
			display: none !important;
		}

		.features-panel.show,
		.features-wrap:hover .features-panel,
		.features-wrap:focus-within .features-panel {
			display: grid !important;
		}

		.features-mobile {
			display: none;
		}

		.lang-wrap::after {
			content: '';
			position: absolute;
			inset-inline: 0;
			top: 100%;
			height: 0.5rem;
		}

		.lang-panel {
			position: absolute;
			top: calc(100% + 0.5rem);
			right: 0;
			left: auto;
			z-index: 50;
			margin: 0;
			display: none;
		}

		.lang-panel.show,
		.lang-wrap:hover .lang-panel,
		.lang-wrap:focus-within .lang-panel {
			display: grid;
		}

		.controls {
			margin: 0;
			padding: 0;
			border: 0;
		}
	}
</style>
