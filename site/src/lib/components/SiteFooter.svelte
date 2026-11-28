<script lang="ts">
	import type { Pathname } from '$app/types';
	import { resolve } from '$app/paths';
	import * as m from '$lib/paraglide/messages';
	import Logo from './Logo.svelte';
</script>

<footer class="footer">
	<div class="shell grid">
		<div>
			<p class="brand"><Logo size={22} /><span>Sigstack</span></p>
			<p class="muted">{m.footer_tagline()}</p>
		</div>
		<div>
			<a class="label" href={resolve('/license' as Pathname)}>{m.footer_legal()}</a>
			<ul>
				<li>
					<a href={resolve('/privacy-policy' as Pathname)}>{m.footer_privacy_policy()}</a>
				</li>
				<li>
					<a href={resolve('/terms' as Pathname)}>{m.footer_terms()}</a>
				</li>
				<li>
					<a href="https://github.com/BreadchainCoop/sigstack-bot" rel="noopener noreferrer"
						>{m.cta_github()}</a
					>
				</li>
			</ul>
		</div>
	</div>
</footer>

<style>
	.footer {
		border-top: 1px solid var(--border);
		background: var(--surface);
		padding: var(--space-7) 0;
	}

	.grid {
		display: grid;
		gap: var(--space-5);
	}

	/* Sync with --bp-md (640px) in app.css */
	@media (min-width: 640px) {
		.grid {
			grid-template-columns: 1.4fr 1fr;
		}
	}

	.brand {
		display: flex;
		align-items: center;
		gap: 0.45rem;
		font-family: var(--font-sans);
		font-weight: 700;
		font-size: 1.1rem;
		margin: 0 0 var(--space-2);
		color: var(--fg);
	}

	.label {
		display: inline-block;
		font-weight: 700;
		margin: 0 0 var(--space-2);
		color: var(--fg);
		text-decoration: none;
	}

	a.label:hover {
		color: var(--accent-text);
	}

	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-2);
	}

	a {
		color: var(--muted);
		text-decoration: none;
		font-weight: 600;
	}

	a:hover {
		color: var(--accent-text);
	}
</style>
