import { resolve } from '$app/paths';
import type { Pathname } from '$app/types';
import { localizeHref } from '$lib/paraglide/runtime';

/**
 * A link to one of the site's own pages, in the reader's current language:
 * `/privacy` stays `/privacy` in English and becomes `/es/privacy` in Spanish.
 * Accepts an optional `#hash`.
 */
export function localHref(href: string): string {
	const hashIndex = href.indexOf('#');
	const path = (hashIndex === -1 ? href : href.slice(0, hashIndex)) || '/';
	const hash = hashIndex === -1 ? '' : href.slice(hashIndex);
	return `${localizeHref(resolve(path as Pathname))}${hash}`;
}
