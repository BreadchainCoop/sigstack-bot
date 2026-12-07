import type { DiagramText } from './types';
import { diagramsEn } from './en';
import { diagramsEs } from './es';
import { diagramsFr } from './fr';

export type { DiagramText } from './types';

/** Diagram text for a locale; anything unknown falls back to English. */
export function getDiagramText(locale: string): DiagramText {
	switch (locale) {
		case 'es':
			return diagramsEs;
		case 'fr':
			return diagramsFr;
		default:
			return diagramsEn;
	}
}
