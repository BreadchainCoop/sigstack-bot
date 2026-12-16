import { afterEach, describe, expect, it, vi } from 'vitest';
import { getContent } from '$lib/content';
import {
	LINK_CODE_MAX_LENGTH,
	copyCommand,
	enableCommand,
	linkCommand,
	planLabelFromSku,
	readLinkCode
} from './checkoutLanding';

describe('readLinkCode', () => {
	it('returns trimmed code from query', () => {
		expect(readLinkCode(new URL('https://example.com/checkout/success/?code=%20abc-1%20'))).toBe(
			'abc-1'
		);
	});

	it('returns null when missing or blank', () => {
		expect(readLinkCode(new URL('https://example.com/checkout/success/'))).toBeNull();
		expect(readLinkCode(new URL('https://example.com/checkout/success/?code='))).toBeNull();
		expect(readLinkCode(new URL('https://example.com/checkout/success/?code=%20%20'))).toBeNull();
	});

	it('returns null when over soft max length', () => {
		const tooLong = 'x'.repeat(LINK_CODE_MAX_LENGTH + 1);
		expect(
			readLinkCode(new URL(`https://example.com/checkout/success/?code=${tooLong}`))
		).toBeNull();
	});

	it('accepts a code at the soft max length', () => {
		const ok = 'y'.repeat(LINK_CODE_MAX_LENGTH);
		expect(readLinkCode(new URL(`https://example.com/checkout/success/?code=${ok}`))).toBe(ok);
	});
});

describe('planLabelFromSku', () => {
	const content = getContent('en');

	it('labels yearly and lifetime plans', () => {
		expect(planLabelFromSku('all-access-3-yearly', content)).toBe('All-access · 3 groups · Yearly');
		expect(planLabelFromSku('lifetime-10', content)).toBe('Lifetime · 10 groups');
	});

	it('resolves all-access pack offer ids', () => {
		expect(planLabelFromSku('all-access-3', content)).toBe('All-access · 3 groups');
		expect(planLabelFromSku('all-access-10', content)).toBe('All-access · 10 groups');
	});

	it('returns null for missing or unknown sku', () => {
		expect(planLabelFromSku(null, content)).toBeNull();
		expect(planLabelFromSku('  ', content)).toBeNull();
		expect(planLabelFromSku('not-a-real-sku', content)).toBeNull();
	});
});

describe('linkCommand', () => {
	it('prefixes !link', () => {
		expect(linkCommand('abc')).toBe('!link abc');
	});
});

describe('enableCommand', () => {
	it('prefixes !enable-sigstack', () => {
		expect(enableCommand('abc')).toBe('!enable-sigstack abc');
	});
});

describe('copyCommand', () => {
	afterEach(() => {
		vi.unstubAllGlobals();
	});

	it('writes the command and returns true', async () => {
		const writeText = vi.fn().mockResolvedValue(undefined);
		vi.stubGlobal('navigator', { clipboard: { writeText } });
		await expect(copyCommand('!link abc')).resolves.toBe(true);
		expect(writeText).toHaveBeenCalledWith('!link abc');
	});

	it('returns false when clipboard write fails', async () => {
		vi.stubGlobal('navigator', {
			clipboard: { writeText: vi.fn().mockRejectedValue(new Error('denied')) }
		});
		await expect(copyCommand('!link abc')).resolves.toBe(false);
	});

	it('returns false when clipboard API is missing', async () => {
		vi.stubGlobal('navigator', {});
		await expect(copyCommand('!link abc')).resolves.toBe(false);
	});
});
