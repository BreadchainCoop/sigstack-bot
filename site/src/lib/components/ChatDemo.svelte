<script lang="ts">
	import Logo from './Logo.svelte';
	import { getLocale } from '$lib/paraglide/runtime';
	import { getContent } from '$lib/content';

	const t = $derived(getContent(getLocale()).ui.chatDemo);

	type Message =
		| { kind: 'member'; who: string; tone: 'blue' | 'aqua' | 'plain'; text: string }
		| { kind: 'voice'; who: string; length: string }
		| { kind: 'bot'; quote: string; text: string; label?: string };

	/** Sample conversation (fictional group and names), the same one the explainer video uses. */
	const messages: Message[] = $derived([
		{ kind: 'member', who: 'Ana', tone: 'blue', text: 'Can someone pick up the flyers?' },
		{ kind: 'bot', quote: 'Ana', text: '¿Alguien puede recoger los volantes?' },
		{ kind: 'member', who: 'Marisol', tone: 'aqua', text: 'Yo puedo a las cinco.' },
		{ kind: 'bot', quote: 'Marisol', text: 'I can at five.' },
		{ kind: 'voice', who: 'Dev', length: '0:12' },
		{
			kind: 'bot',
			quote: `Dev · ${t.voiceQuote}`,
			label: t.transcriptLabel,
			text: 'Running ten minutes late, start without me.'
		}
	]);

	// A fixed waveform, so server and client render the same bars.
	const bars = [12, 22, 30, 18, 26, 34, 20, 14, 28, 24, 16, 30, 22, 12, 26, 18, 32, 20, 14, 24];
</script>

<figure class="chat" aria-labelledby="chat-demo-caption">
	<figcaption id="chat-demo-caption" class="sr-only">{t.caption}</figcaption>
	<div class="chat-head" aria-hidden="true">
		<span class="avatar">RT</span>
		<span class="names">
			<span class="group">Riverside Tenants</span>
			<span class="meta">{t.groupMeta}</span>
		</span>
	</div>
	<ol class="feed">
		{#each messages as m, i (i)}
			<li class="msg {m.kind}" style="--i: {i}">
				{#if m.kind === 'bot'}
					<span class="who bot-name"><Logo size={16} /><span>Sigstack</span></span>
					<div class="bubble">
						<span class="quote">{m.quote}</span>
						{#if m.label}<strong class="label">{m.label}</strong>{/if}
						{m.text}
					</div>
				{:else if m.kind === 'voice'}
					<span class="who tone-blue">{m.who}</span>
					<div class="bubble vn">
						<span class="play" aria-hidden="true"></span>
						<span class="bars" aria-hidden="true">
							{#each bars as h, b (b)}<i style="height: {h}px"></i>{/each}
						</span>
						<span class="length"><span class="sr-only">{t.voiceMessage}, </span>{m.length}</span>
					</div>
				{:else}
					<span class="who tone-{m.tone}">{m.who}</span>
					<div class="bubble">{m.text}</div>
				{/if}
			</li>
		{/each}
	</ol>
</figure>

<style>
	.chat {
		margin: 0;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-lg);
		box-shadow: 0 30px 70px color-mix(in srgb, #000 22%, transparent);
		overflow: hidden;
		max-width: 30rem;
		justify-self: center;
		width: 100%;
	}

	.chat-head {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-3) var(--space-4);
		border-bottom: 1px solid var(--border);
	}

	.avatar {
		width: 2.4rem;
		height: 2.4rem;
		border-radius: 50%;
		display: grid;
		place-items: center;
		font-weight: 700;
		font-size: 0.85rem;
		color: #fff;
		background: var(--accent-strong);
		flex: none;
	}

	.names {
		display: flex;
		flex-direction: column;
		line-height: 1.25;
	}

	.group {
		font-weight: 700;
	}

	.meta {
		font-size: 0.8rem;
		color: var(--muted);
	}

	.feed {
		list-style: none;
		margin: 0;
		padding: var(--space-3) var(--space-4) var(--space-4);
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.msg {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 0.2rem;
		animation: arrive 0.45s ease-out both;
		animation-delay: calc(var(--i) * 0.55s + 0.2s);
	}

	.who {
		font-size: 0.75rem;
		font-weight: 700;
		margin-left: 0.75rem;
		display: inline-flex;
		align-items: center;
		gap: 0.3rem;
	}

	.tone-blue {
		color: var(--accent-text);
	}

	.tone-aqua,
	.bot-name {
		color: var(--accent-2);
	}

	.tone-plain {
		color: var(--muted);
	}

	.bubble {
		max-width: 85%;
		padding: 0.55rem 0.85rem;
		border-radius: 1.1rem;
		background: color-mix(in srgb, var(--fg) 7%, var(--surface));
		font-size: 0.95rem;
		line-height: 1.4;
	}

	.bot .bubble {
		background: color-mix(in srgb, var(--brand-aqua) 12%, var(--surface));
		border: 1px solid color-mix(in srgb, var(--brand-aqua) 45%, var(--surface));
	}

	.quote {
		display: block;
		font-size: 0.78rem;
		color: var(--muted);
		border-left: 3px solid var(--brand-aqua);
		padding: 0.1rem 0.5rem;
		margin-bottom: 0.3rem;
		border-radius: 3px;
		background: color-mix(in srgb, var(--fg) 5%, transparent);
	}

	.label {
		color: var(--accent-2);
	}

	.vn {
		display: flex;
		align-items: center;
		gap: 0.6rem;
	}

	.play {
		width: 1.8rem;
		height: 1.8rem;
		border-radius: 50%;
		background: var(--fg);
		position: relative;
		flex: none;
	}

	.play::after {
		content: '';
		position: absolute;
		left: 0.68rem;
		top: 0.5rem;
		border-left: 0.6rem solid var(--surface);
		border-top: 0.4rem solid transparent;
		border-bottom: 0.4rem solid transparent;
	}

	.bars {
		display: flex;
		align-items: center;
		gap: 3px;
		height: 34px;
	}

	.bars i {
		width: 3px;
		border-radius: 2px;
		background: var(--brand-aqua);
	}

	.length {
		font-size: 0.8rem;
		color: var(--muted);
	}

	@keyframes arrive {
		from {
			opacity: 0;
			transform: translateY(10px);
		}
		to {
			opacity: 1;
			transform: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.msg {
			animation: none;
		}
	}
</style>
