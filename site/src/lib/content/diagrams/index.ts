import type { DiagramText } from './types';
import { diagramsEn } from './en';

export type { DiagramText } from './types';

/** Every locale returns English for now; Spanish and French files will be added later. */
export function getDiagramText(locale: string): DiagramText {
	switch (locale) {
		default:
			return diagramsEn;
	}
}
