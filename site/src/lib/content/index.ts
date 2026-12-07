import type { SiteContent } from './types';
import { en } from './en';
import { es } from './es';
import { fr } from './fr';

/** Page copy for a locale; anything unknown falls back to English. */
export function getContent(locale: string): SiteContent {
	switch (locale) {
		case 'es':
			return es;
		case 'fr':
			return fr;
		default:
			return en;
	}
}
