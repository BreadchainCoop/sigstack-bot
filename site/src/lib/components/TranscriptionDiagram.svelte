<script lang="ts">
	import ProductCommandList from '$lib/components/ProductCommandList.svelte';
	import { transcriptionMenu } from '$lib/content/productMenus';
	import { getLocale } from '$lib/paraglide/runtime';
	import { getDiagramText } from '$lib/content/diagrams';

	const t = $derived(getDiagramText(getLocale()));
</script>

<figure class="diagram diagram-panel" aria-labelledby="tx-diagram-title">
	<p id="tx-diagram-title" class="sr-only">{t.transcription.srDescription}</p>

	<svg viewBox="0 0 520 280" role="img" aria-hidden="true" class="canvas">
		<g class="node">
			<rect x="80" y="24" width="360" height="220" rx="10" class="card" />
			<text x="260" y="52" text-anchor="middle" class="label">{t.transcription.groupLabel}</text>
			<text x="260" y="70" text-anchor="middle" class="tag">{t.transcription.speechToTextTag}</text>

			<!-- Voice note -->
			<rect x="108" y="92" width="220" height="52" rx="8" class="bubble" />
			<text x="120" y="110" class="who">{t.transcription.memberName}</text>
			<text x="120" y="128" class="msg">{t.transcription.voiceNoteLabel}</text>

			<!-- Arrow hint -->
			<text x="260" y="168" text-anchor="middle" class="arrow">↓</text>

			<!-- Transcript reply -->
			<rect x="128" y="180" width="280" height="48" rx="8" class="bubble bubble-reply" />
			<text x="140" y="198" class="who">{t.transcription.botReplyLabel}</text>
			<text x="140" y="214" class="msg">{t.transcription.transcriptMessage}</text>
		</g>
	</svg>

	<figcaption class="footer diagram-footer">
		<div class="caption">
			<ul class="rules">
				<li>
					<strong>{t.transcription.ruleOptInLabel}</strong>
					{t.transcription.ruleOptInBefore}<code>!transcribe</code>{t.transcription.ruleOptInAfter}
				</li>
				<li>
					<strong>{t.transcription.rulePrivacySttLabel}</strong>
					{t.transcription.rulePrivacySttText}
				</li>
				<li>
					<strong>{t.transcription.ruleComposesLabel}</strong>
					{t.transcription.ruleComposesText}
				</li>
			</ul>
		</div>
		<ProductCommandList id="tx-commands" menu={transcriptionMenu} />
	</figcaption>
</figure>

<style>
	.canvas {
		display: block;
		width: 100%;
		max-width: 36rem;
		height: auto;
		margin-inline: auto;
	}

	.card {
		fill: var(--bg);
		stroke: var(--border);
		stroke-width: 1.25;
	}

	.label {
		fill: var(--fg);
		font-family: var(--font-sans);
		font-size: 12px;
		font-weight: 700;
	}

	.tag {
		fill: var(--accent-text);
		font-family: var(--font-sans);
		font-size: 10px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
	}

	.bubble {
		fill: color-mix(in srgb, var(--accent) 12%, var(--surface));
		stroke: var(--border);
		stroke-width: 1;
	}

	.bubble-reply {
		fill: color-mix(in srgb, var(--accent-2) 14%, var(--surface));
	}

	.who {
		fill: var(--muted);
		font-family: var(--font-sans);
		font-size: 9px;
		font-weight: 700;
	}

	.msg {
		fill: var(--fg);
		font-family: var(--font-sans);
		font-size: 11px;
	}

	.arrow {
		fill: var(--muted);
		font-family: var(--font-sans);
		font-size: 14px;
	}

	.caption {
		margin: 0;
		flex: 1 1 12rem;
		font-size: 0.95rem;
		color: var(--muted);
		max-width: 42rem;
	}

	.rules {
		margin: 0;
		padding-left: 1.15rem;
		display: grid;
		gap: var(--space-2);
	}

	.rules strong {
		color: var(--fg);
		font-weight: 600;
	}

	.rules code {
		font-size: 0.9em;
		color: var(--fg);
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
</style>
