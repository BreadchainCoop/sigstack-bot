import { paraglideVitePlugin } from '@inlang/paraglide-js';
import { defineConfig } from 'vitest/config';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';

const base = (process.env.BASE_PATH ?? '/sigstack-bot/sigstack') as `/${string}` | '';
const origin = ':protocol://:domain(.*)::port?';
/** Languages other than English; each is served under its own prefix, e.g. /es/. */
const translated = ['es', 'fr', 'zh', 'ja'];
/** Every prerendered page, so each language gets its own copy. */
const pages = [
	'',
	'/privacy',
	'/privacy-policy',
	'/refund-policy',
	'/terms',
	'/plans',
	'/get-started',
	'/alpha',
	'/checkout/success',
	'/checkout/cancel'
];

export default defineConfig({
	plugins: [
		sveltekit({
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			adapter: adapter({
				fallback: undefined,
				strict: true
			}),
			paths: {
				base,
				// Absolute links, so the /es/ and /fr/ prefixes can be added to them.
				relative: false
			},
			prerender: {
				handleMissingId: 'warn',
				// Spanish and French copies of every page live under /es/ and /fr/.
				entries: ['*', ...translated.flatMap((l) => pages.map((p) => `/${l}${p}` as const))]
			}
		}),

		paraglideVitePlugin({
			project: './project.inlang',
			outdir: './src/lib/paraglide',
			emitTsDeclarations: true,
			// The language comes from the address: English at /, others under their prefix (/es/, /zh/, ...).
			strategy: ['url', 'baseLocale'],
			urlPatterns: [
				{
					pattern: `${origin}${base}/:path(.*)?`,
					localized: [
						...translated.map((l) => [l, `${origin}${base}/${l}/:path(.*)?`] as [string, string]),
						['en', `${origin}${base}/:path(.*)?`]
					]
				}
			]
		})
	],
	test: {
		expect: { requireAssertions: true },
		projects: [
			{
				extends: './vite.config.ts',
				test: {
					name: 'server',
					environment: 'node',
					include: ['src/**/*.{test,spec}.{js,ts}'],
					exclude: ['src/**/*.svelte.{test,spec}.{js,ts}']
				}
			}
		]
	}
});
