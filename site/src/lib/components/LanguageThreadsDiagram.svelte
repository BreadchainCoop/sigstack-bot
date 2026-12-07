<script lang="ts">
	/** Language Threads: main→sidecars, then sidecar reply→main + other sidecars. */
	import ProductCommandList from '$lib/components/ProductCommandList.svelte';
	import LanguageCatalog from '$lib/components/LanguageCatalog.svelte';
	import { threadsMenu } from '$lib/content/productMenus';
	import { getLocale } from '$lib/paraglide/runtime';
	import { getDiagramText } from '$lib/content/diagrams';

	const t = $derived(getDiagramText(getLocale()));
</script>

<figure class="diagram diagram-panel" aria-labelledby="lt-diagram-title">
	<p id="lt-diagram-title" class="sr-only">{t.languageThreads.srDescription}</p>

	<!-- Wide: hub-and-spoke (sync show/hide with --bp-lg / 980px) -->
	<svg viewBox="0 0 780 520" role="img" aria-hidden="true" class="canvas layout-wide">
		<g class="wires" fill="none" stroke-width="1.5" stroke-linecap="round">
			<path class="wire wire-hub-es" d="M390 166 L120 250" />
			<path class="wire wire-hub-en" d="M390 166 L390 250" />
			<path class="wire wire-hub-fr" d="M390 166 L660 250" />
			<path class="wire wire-es-en" d="M210 340 L300 340" />
			<path class="wire wire-es-fr" d="M210 358 L570 358" />
		</g>

		<circle class="pulse pulse-down-es pulse-wide" r="4" />
		<circle class="pulse pulse-down-en pulse-wide" r="4" />
		<circle class="pulse pulse-down-fr pulse-wide" r="4" />
		<circle class="pulse pulse-up-main pulse-wide" r="4" />
		<circle class="pulse pulse-across-en pulse-wide" r="4" />
		<circle class="pulse pulse-across-fr pulse-wide" r="4" />

		<g class="node main">
			<rect x="270" y="20" width="240" height="138" rx="10" class="card card-main" />
			<text x="390" y="42" text-anchor="middle" class="label"
				>{t.languageThreads.mainGroupLabel}</text
			>
			<text x="390" y="58" text-anchor="middle" class="tag tag-main-p2"
				>{t.languageThreads.mainRelayTag}</text
			>

			<g class="phase phase1-main">
				<rect x="288" y="68" width="204" height="34" rx="8" class="bubble" />
				<text x="300" y="82" class="who">{t.languageThreads.organizerName}</text>
				<text x="300" y="96" class="msg">{t.languageThreads.organizerMessageMain}</text>
			</g>
			<g class="phase phase2-main">
				<rect x="288" y="110" width="204" height="34" rx="8" class="bubble" />
				<text x="300" y="124" class="who">{t.languageThreads.replierInMainLabel}</text>
				<text x="300" y="138" class="msg">{t.languageThreads.replyMessageSpanish}</text>
			</g>
		</g>

		<g class="node side side-es">
			<rect x="30" y="270" width="180" height="168" rx="10" class="card card-es" />
			<text x="120" y="294" text-anchor="middle" class="label"
				>{t.languageThreads.spanishThreadLabel}</text
			>
			<text x="120" y="312" text-anchor="middle" class="tag tag-es-p1"
				>{t.languageThreads.relayTag}</text
			>
			<text x="120" y="312" text-anchor="middle" class="tag tag-es-p2"
				>{t.languageThreads.replyTag}</text
			>

			<g class="phase phase1-es">
				<rect x="42" y="326" width="156" height="40" rx="8" class="bubble" />
				<text x="54" y="342" class="who">{t.languageThreads.organizerName}</text>
				<text x="54" y="356" class="msg">{t.languageThreads.organizerMessageMain}</text>
			</g>
			<g class="phase phase2-es">
				<rect x="42" y="376" width="156" height="46" rx="8" class="bubble" />
				<text x="54" y="392" class="who">{t.languageThreads.replierName}</text>
				<text x="54" y="408" class="msg">{t.languageThreads.replyMessageSpanish}</text>
			</g>
		</g>

		<g class="node side side-en">
			<rect x="300" y="270" width="180" height="168" rx="10" class="card card-en" />
			<text x="390" y="294" text-anchor="middle" class="label"
				>{t.languageThreads.englishThreadLabel}</text
			>
			<text x="390" y="312" text-anchor="middle" class="tag tag-both"
				>{t.languageThreads.translateTag}</text
			>

			<g class="phase phase1-en">
				<rect x="312" y="326" width="156" height="40" rx="8" class="bubble" />
				<text x="324" y="342" class="who">{t.languageThreads.organizerName}</text>
				<text x="324" y="356" class="msg">{t.languageThreads.organizerMessageEnglish}</text>
			</g>
			<g class="phase phase2-en">
				<rect x="312" y="376" width="156" height="46" rx="8" class="bubble" />
				<text x="324" y="392" class="who">{t.languageThreads.replierName}</text>
				<text x="324" y="408" class="msg">{t.languageThreads.replyMessageEnglish}</text>
			</g>
		</g>

		<g class="node side side-fr">
			<rect x="570" y="270" width="180" height="168" rx="10" class="card card-fr" />
			<text x="660" y="294" text-anchor="middle" class="label"
				>{t.languageThreads.frenchThreadLabel}</text
			>
			<text x="660" y="312" text-anchor="middle" class="tag tag-both"
				>{t.languageThreads.translateTag}</text
			>

			<g class="phase phase1-fr">
				<rect x="582" y="326" width="156" height="40" rx="8" class="bubble" />
				<text x="594" y="342" class="who">{t.languageThreads.organizerName}</text>
				<text x="594" y="356" class="msg">{t.languageThreads.organizerMessageFrench}</text>
			</g>
			<g class="phase phase2-fr">
				<rect x="582" y="376" width="156" height="46" rx="8" class="bubble" />
				<text x="594" y="392" class="who">{t.languageThreads.replierName}</text>
				<text x="594" y="408" class="msg">{t.languageThreads.replyMessageFrench}</text>
			</g>
		</g>

		<g class="legend" transform="translate(30, 460)">
			<circle cx="6" cy="0" r="4" class="leg-dot relay" />
			<text x="16" y="4" class="leg-text">{t.languageThreads.legendRelay}</text>
			<circle cx="200" cy="0" r="4" class="leg-dot translate" />
			<text x="210" y="4" class="leg-text">{t.languageThreads.legendTranslate}</text>
			<text x="16" y="24" class="leg-text">{t.languageThreads.legendLoop}</text>
		</g>
	</svg>

	<!-- Narrow: stacked cards for readable labels on phones -->
	<svg viewBox="0 0 360 820" role="img" aria-hidden="true" class="canvas layout-narrow">
		<g class="wires" fill="none" stroke-width="1.5" stroke-linecap="round">
			<path class="wire wire-hub-es" d="M170 154 L170 200" />
			<path class="wire wire-hub-en" d="M300 154 L300 400" />
			<path class="wire wire-hub-fr" d="M60 154 L60 600" />
			<path class="wire wire-es-en" d="M180 368 L180 400" />
			<path class="wire wire-es-fr" d="M60 368 L60 600 L180 600" />
		</g>

		<circle class="pulse pulse-down-es pulse-narrow" r="4" />
		<circle class="pulse pulse-down-en pulse-narrow" r="4" />
		<circle class="pulse pulse-down-fr pulse-narrow" r="4" />
		<circle class="pulse pulse-up-main pulse-narrow" r="4" />
		<circle class="pulse pulse-across-en pulse-narrow" r="4" />
		<circle class="pulse pulse-across-fr pulse-narrow" r="4" />

		<g class="node main">
			<rect x="40" y="16" width="280" height="138" rx="10" class="card card-main" />
			<text x="180" y="40" text-anchor="middle" class="label"
				>{t.languageThreads.mainGroupLabel}</text
			>
			<text x="180" y="56" text-anchor="middle" class="tag tag-main-p2"
				>{t.languageThreads.mainRelayTag}</text
			>

			<g class="phase phase1-main">
				<rect x="56" y="68" width="248" height="34" rx="8" class="bubble" />
				<text x="68" y="82" class="who">{t.languageThreads.organizerName}</text>
				<text x="68" y="96" class="msg">{t.languageThreads.organizerMessageMain}</text>
			</g>
			<g class="phase phase2-main">
				<rect x="56" y="110" width="248" height="34" rx="8" class="bubble" />
				<text x="68" y="124" class="who">{t.languageThreads.replierInMainLabel}</text>
				<text x="68" y="138" class="msg">{t.languageThreads.replyMessageSpanish}</text>
			</g>
		</g>

		<g class="node side side-es">
			<rect x="40" y="200" width="280" height="168" rx="10" class="card card-es" />
			<text x="180" y="224" text-anchor="middle" class="label"
				>{t.languageThreads.spanishThreadLabel}</text
			>
			<text x="180" y="242" text-anchor="middle" class="tag tag-es-p1"
				>{t.languageThreads.relayTag}</text
			>
			<text x="180" y="242" text-anchor="middle" class="tag tag-es-p2"
				>{t.languageThreads.replyTag}</text
			>

			<g class="phase phase1-es">
				<rect x="56" y="256" width="248" height="40" rx="8" class="bubble" />
				<text x="68" y="272" class="who">{t.languageThreads.organizerName}</text>
				<text x="68" y="286" class="msg">{t.languageThreads.organizerMessageMain}</text>
			</g>
			<g class="phase phase2-es">
				<rect x="56" y="306" width="248" height="46" rx="8" class="bubble" />
				<text x="68" y="322" class="who">{t.languageThreads.replierName}</text>
				<text x="68" y="338" class="msg">{t.languageThreads.replyMessageSpanish}</text>
			</g>
		</g>

		<g class="node side side-en">
			<rect x="40" y="400" width="280" height="168" rx="10" class="card card-en" />
			<text x="180" y="424" text-anchor="middle" class="label"
				>{t.languageThreads.englishThreadLabel}</text
			>
			<text x="180" y="442" text-anchor="middle" class="tag tag-both"
				>{t.languageThreads.translateTag}</text
			>

			<g class="phase phase1-en">
				<rect x="56" y="456" width="248" height="40" rx="8" class="bubble" />
				<text x="68" y="472" class="who">{t.languageThreads.organizerName}</text>
				<text x="68" y="486" class="msg">{t.languageThreads.organizerMessageEnglish}</text>
			</g>
			<g class="phase phase2-en">
				<rect x="56" y="506" width="248" height="46" rx="8" class="bubble" />
				<text x="68" y="522" class="who">{t.languageThreads.replierName}</text>
				<text x="68" y="538" class="msg">{t.languageThreads.replyMessageEnglish}</text>
			</g>
		</g>

		<g class="node side side-fr">
			<rect x="40" y="600" width="280" height="168" rx="10" class="card card-fr" />
			<text x="180" y="624" text-anchor="middle" class="label"
				>{t.languageThreads.frenchThreadLabel}</text
			>
			<text x="180" y="642" text-anchor="middle" class="tag tag-both"
				>{t.languageThreads.translateTag}</text
			>

			<g class="phase phase1-fr">
				<rect x="56" y="656" width="248" height="40" rx="8" class="bubble" />
				<text x="68" y="672" class="who">{t.languageThreads.organizerName}</text>
				<text x="68" y="686" class="msg">{t.languageThreads.organizerMessageFrench}</text>
			</g>
			<g class="phase phase2-fr">
				<rect x="56" y="706" width="248" height="46" rx="8" class="bubble" />
				<text x="68" y="722" class="who">{t.languageThreads.replierName}</text>
				<text x="68" y="738" class="msg">{t.languageThreads.replyMessageFrench}</text>
			</g>
		</g>

		<g class="legend" transform="translate(24, 788)">
			<circle cx="6" cy="0" r="4" class="leg-dot relay" />
			<text x="16" y="4" class="leg-text">{t.languageThreads.legendRelay}</text>
			<circle cx="6" cy="18" r="4" class="leg-dot translate" />
			<text x="16" y="22" class="leg-text">{t.languageThreads.legendTranslate}</text>
		</g>
	</svg>

	<figcaption class="footer diagram-footer">
		<div class="caption">
			<ul class="rules">
				<li>
					<strong>{t.languageThreads.ruleMainToSidecarsLabel}</strong>
					{t.languageThreads.ruleMainToSidecarsText}
				</li>
				<li>
					<strong>{t.languageThreads.ruleSidecarToMainLabel}</strong>
					{t.languageThreads.ruleSidecarToMainText}
				</li>
				<li>
					<strong>{t.languageThreads.ruleSidecarToSidecarsLabel}</strong>
					{t.languageThreads.ruleSidecarToSidecarsText}
				</li>
			</ul>
		</div>
		<ProductCommandList id="lt-commands" menu={threadsMenu} />
		<LanguageCatalog id="lt-langs" defaultFeature="threads" />
	</figcaption>
</figure>

<style>
	.canvas {
		display: block;
		width: 100%;
		height: auto;
	}

	.layout-narrow {
		display: none;
	}

	/* Sync with --bp-lg (980px): stacked geometry below desktop nav */
	@media (max-width: 979px) {
		.layout-wide {
			display: none;
		}

		.layout-narrow {
			display: block;
			max-width: 24rem;
			margin-inline: auto;
		}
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
		font-family: var(--font-sans);
		font-size: 10px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		fill: var(--accent-text);
		opacity: 0;
	}

	.wires path {
		stroke: var(--border);
	}

	.wire-es-en,
	.wire-es-fr {
		stroke-dasharray: 4 4;
	}

	.pulse {
		fill: var(--accent);
		opacity: 0;
	}

	.bubble {
		fill: color-mix(in srgb, var(--accent) 12%, var(--surface));
		stroke: var(--border);
		stroke-width: 1;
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

	.phase {
		opacity: 0;
	}

	.leg-text {
		fill: var(--muted);
		font-family: var(--font-sans);
		font-size: 11px;
	}

	.leg-dot.relay {
		fill: var(--accent);
	}

	.leg-dot.translate {
		fill: var(--accent-2);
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

	/* 13s: 0–32% main→threads, 32–100% Spanish reply */

	@keyframes phase1-show {
		0%,
		4% {
			opacity: 0;
		}
		8%,
		88% {
			opacity: 1;
		}
		94%,
		100% {
			opacity: 0;
		}
	}

	@keyframes phase1-late {
		0%,
		12% {
			opacity: 0;
		}
		18%,
		88% {
			opacity: 1;
		}
		94%,
		100% {
			opacity: 0;
		}
	}

	@keyframes phase2-show {
		0%,
		32% {
			opacity: 0;
		}
		37%,
		88% {
			opacity: 1;
		}
		94%,
		100% {
			opacity: 0;
		}
	}

	@keyframes phase2-late {
		0%,
		40% {
			opacity: 0;
		}
		45%,
		88% {
			opacity: 1;
		}
		94%,
		100% {
			opacity: 0;
		}
	}

	@keyframes tag-p1 {
		0%,
		10% {
			opacity: 0;
		}
		16%,
		32% {
			opacity: 1;
		}
		37%,
		100% {
			opacity: 0;
		}
	}

	@keyframes tag-p2 {
		0%,
		38% {
			opacity: 0;
		}
		43%,
		88% {
			opacity: 1;
		}
		94%,
		100% {
			opacity: 0;
		}
	}

	@keyframes tag-both-phases {
		0%,
		10% {
			opacity: 0;
		}
		16%,
		88% {
			opacity: 1;
		}
		94%,
		100% {
			opacity: 0;
		}
	}

	@keyframes wire-hub-es-both {
		0%,
		8% {
			stroke: var(--border);
			stroke-width: 1.5;
		}
		14%,
		24% {
			stroke: var(--accent);
			stroke-width: 2;
		}
		28%,
		34% {
			stroke: var(--border);
			stroke-width: 1.5;
		}
		40%,
		58% {
			stroke: var(--accent);
			stroke-width: 2;
		}
		68%,
		100% {
			stroke: var(--border);
			stroke-width: 1.5;
		}
	}

	@keyframes wire-hub-down {
		0%,
		8% {
			stroke: var(--border);
			stroke-width: 1.5;
		}
		14%,
		32% {
			stroke: var(--accent);
			stroke-width: 2;
		}
		40%,
		100% {
			stroke: var(--border);
			stroke-width: 1.5;
		}
	}

	@keyframes wire-cross {
		0%,
		38% {
			stroke: var(--border);
			stroke-width: 1.5;
		}
		43%,
		62% {
			stroke: var(--accent-2);
			stroke-width: 2;
		}
		72%,
		100% {
			stroke: var(--border);
			stroke-width: 1.5;
		}
	}

	@keyframes pulse-down {
		0%,
		10% {
			opacity: 0;
			offset-distance: 0%;
		}
		12% {
			opacity: 1;
		}
		22% {
			opacity: 1;
			offset-distance: 100%;
		}
		24%,
		100% {
			opacity: 0;
			offset-distance: 100%;
		}
	}

	@keyframes pulse-up {
		0%,
		34% {
			opacity: 0;
			offset-distance: 0%;
		}
		36% {
			opacity: 1;
		}
		46% {
			opacity: 1;
			offset-distance: 100%;
		}
		48%,
		100% {
			opacity: 0;
			offset-distance: 100%;
		}
	}

	@keyframes pulse-across {
		0%,
		40% {
			opacity: 0;
			offset-distance: 0%;
		}
		42% {
			opacity: 1;
		}
		52% {
			opacity: 1;
			offset-distance: 100%;
		}
		54%,
		100% {
			opacity: 0;
			offset-distance: 100%;
		}
	}

	@keyframes flash-es-both {
		0%,
		14% {
			stroke: var(--border);
		}
		18%,
		28% {
			stroke: var(--accent);
		}
		36%,
		46% {
			stroke: var(--border);
		}
		50%,
		60% {
			stroke: var(--accent);
		}
		68%,
		100% {
			stroke: var(--border);
		}
	}

	@keyframes flash-en-both {
		0%,
		15% {
			stroke: var(--border);
		}
		19%,
		29% {
			stroke: var(--accent);
		}
		37%,
		48% {
			stroke: var(--border);
		}
		52%,
		62% {
			stroke: var(--accent);
		}
		70%,
		100% {
			stroke: var(--border);
		}
	}

	@keyframes flash-fr-both {
		0%,
		16% {
			stroke: var(--border);
		}
		20%,
		30% {
			stroke: var(--accent);
		}
		38%,
		50% {
			stroke: var(--border);
		}
		54%,
		64% {
			stroke: var(--accent);
		}
		72%,
		100% {
			stroke: var(--border);
		}
	}

	@keyframes flash-main-p2 {
		0%,
		40% {
			stroke: var(--border);
		}
		44%,
		54% {
			stroke: var(--accent);
		}
		62%,
		100% {
			stroke: var(--border);
		}
	}

	.phase1-main {
		animation: phase1-show 13s ease-in-out infinite;
	}

	.phase1-es,
	.phase1-en,
	.phase1-fr {
		animation: phase1-late 13s ease-in-out infinite;
	}

	.phase2-es {
		animation: phase2-show 13s ease-in-out infinite;
	}

	.phase2-main,
	.phase2-en,
	.phase2-fr {
		animation: phase2-late 13s ease-in-out infinite;
	}

	.tag-es-p1 {
		animation: tag-p1 13s ease-in-out infinite;
	}

	.tag-es-p2,
	.tag-main-p2 {
		animation: tag-p2 13s ease-in-out infinite;
	}

	.tag-both {
		animation: tag-both-phases 13s ease-in-out infinite;
	}

	.wire-hub-es {
		animation: wire-hub-es-both 13s ease-in-out infinite;
	}

	.wire-hub-en,
	.wire-hub-fr {
		animation: wire-hub-down 13s ease-in-out infinite;
	}

	.wire-es-en,
	.wire-es-fr {
		animation: wire-cross 13s ease-in-out infinite;
	}

	.card-es {
		animation: flash-es-both 13s ease-in-out infinite;
	}

	.card-en {
		animation: flash-en-both 13s ease-in-out infinite;
	}

	.card-fr {
		animation: flash-fr-both 13s ease-in-out infinite;
	}

	.card-main {
		animation: flash-main-p2 13s ease-in-out infinite;
	}

	/* Wide geometry offset-paths */
	.pulse-wide.pulse-down-es {
		offset-path: path('M390 166 L120 250');
		animation: pulse-down 13s linear infinite;
	}

	.pulse-wide.pulse-down-en {
		offset-path: path('M390 166 L390 250');
		fill: var(--accent-2);
		animation: pulse-down 13s linear infinite;
		animation-delay: 0.2s;
	}

	.pulse-wide.pulse-down-fr {
		offset-path: path('M390 166 L660 250');
		fill: var(--accent-2);
		animation: pulse-down 13s linear infinite;
		animation-delay: 0.4s;
	}

	.pulse-wide.pulse-up-main {
		offset-path: path('M120 250 L390 166');
		animation: pulse-up 13s linear infinite;
	}

	.pulse-wide.pulse-across-en {
		offset-path: path('M210 340 L300 340');
		fill: var(--accent-2);
		animation: pulse-across 13s linear infinite;
	}

	.pulse-wide.pulse-across-fr {
		offset-path: path('M210 358 L570 358');
		fill: var(--accent-2);
		animation: pulse-across 13s linear infinite;
		animation-delay: 0.15s;
	}

	/* Narrow stacked geometry offset-paths */
	.pulse-narrow.pulse-down-es {
		offset-path: path('M170 154 L170 200');
		animation: pulse-down 13s linear infinite;
	}

	.pulse-narrow.pulse-down-en {
		offset-path: path('M300 154 L300 400');
		fill: var(--accent-2);
		animation: pulse-down 13s linear infinite;
		animation-delay: 0.2s;
	}

	.pulse-narrow.pulse-down-fr {
		offset-path: path('M60 154 L60 600');
		fill: var(--accent-2);
		animation: pulse-down 13s linear infinite;
		animation-delay: 0.4s;
	}

	.pulse-narrow.pulse-up-main {
		offset-path: path('M170 200 L170 154');
		animation: pulse-up 13s linear infinite;
	}

	.pulse-narrow.pulse-across-en {
		offset-path: path('M180 368 L180 400');
		fill: var(--accent-2);
		animation: pulse-across 13s linear infinite;
	}

	.pulse-narrow.pulse-across-fr {
		offset-path: path('M60 368 L60 600 L180 600');
		fill: var(--accent-2);
		animation: pulse-across 13s linear infinite;
		animation-delay: 0.15s;
	}

	@media (prefers-reduced-motion: reduce) {
		.phase,
		.tag,
		.wire,
		.pulse,
		.card {
			animation: none !important;
		}

		.phase1-main,
		.phase1-es,
		.phase1-en,
		.phase1-fr,
		.tag-es-p1,
		.tag-both {
			opacity: 1;
		}

		.phase2-main,
		.phase2-es,
		.phase2-en,
		.phase2-fr,
		.tag-es-p2,
		.tag-main-p2 {
			opacity: 0;
		}

		.pulse {
			opacity: 0;
		}
	}
</style>
