import { describe, expect, it } from 'vitest';
import { getContent } from './index';

describe('getContent', () => {
	it('returns English content for en', () => {
		const c = getContent('en');
		expect(c.meta.siteName).toBe('Sigstack');
		expect(c.pages.home.title).toBe('Does your Signal group speak more than one language?');
		expect(c.pages.home.lead).not.toContain('Placeholder');
		expect(c.pages.getStarted.steps).toHaveLength(4);
		expect(c.pages.getStarted.hubCommands.length).toBeGreaterThan(0);
		expect(c.pages.features.title).toBe('Features');
		expect(c.pages.features.sections.map((s) => s.id)).toEqual([
			'in-chat',
			'language-threads',
			'transcription'
		]);
		for (const s of c.pages.features.sections) expect(s.blurb).not.toBe('');
		const faq = c.pages.faq.groups.flatMap((g) => g.items.map((i) => i.q));
		expect(faq).toContain('What is a TEE?');
		expect(faq).toContain('How does a TEE keep my messages private?');
		expect(JSON.stringify(c.pages.faq)).not.toMatch(/Phala|NEAR|Whisper|alpha/i);
		const policy = JSON.stringify(c.legalPrivacy);
		expect(policy).toContain('contact@bread.coop');
		expect(policy).not.toMatch(/Phala|NEAR|Whisper/);
	});

	it('falls back to English for es and fr stubs', () => {
		expect(getContent('es').pages.features.title).toBe(getContent('en').pages.features.title);
		expect(getContent('fr').pages.plans.title).toBe(getContent('en').pages.plans.title);
	});
});
