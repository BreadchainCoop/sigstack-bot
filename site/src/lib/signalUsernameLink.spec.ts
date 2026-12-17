import { describe, expect, it } from 'vitest';
import {
	E2E_SIGNAL_USERNAME_LINK,
	E2E_SIGNAL_USERNAME_TOKEN,
	E2E_SIGNAL_USERNAME,
	resolveSignalUsername,
	resolveSignalUsernameLink,
	splitUsernameCopy,
	SIGNAL_USERNAME_LINK_PREFIX
} from './signalUsernameLink';

describe('resolveSignalUsernameLink', () => {
	it('assembles href from token', () => {
		expect(resolveSignalUsernameLink('  abcTOKEN  ')).toBe(
			`${SIGNAL_USERNAME_LINK_PREFIX}abcTOKEN`
		);
	});

	it('returns empty when env missing or blank', () => {
		expect(resolveSignalUsernameLink(undefined)).toBe('');
		expect(resolveSignalUsernameLink(null)).toBe('');
		expect(resolveSignalUsernameLink('')).toBe('');
		expect(resolveSignalUsernameLink('   ')).toBe('');
	});

	it('rejects full URLs and placeholders', () => {
		expect(resolveSignalUsernameLink('https://signal.me/#eu/abc')).toBe('');
		expect(resolveSignalUsernameLink('https://signal.me/')).toBe('');
		expect(resolveSignalUsernameLink('YOUR_USERNAME_TOKEN_HERE')).toBe('');
		expect(resolveSignalUsernameLink('a/b')).toBe('');
	});

	it('e2e stubs stay consistent', () => {
		expect(E2E_SIGNAL_USERNAME_LINK).toBe(
			`${SIGNAL_USERNAME_LINK_PREFIX}${E2E_SIGNAL_USERNAME_TOKEN}`
		);
		expect(resolveSignalUsernameLink(E2E_SIGNAL_USERNAME_TOKEN)).toBe(E2E_SIGNAL_USERNAME_LINK);
	});
});

describe('resolveSignalUsername', () => {
	it('accepts a Signal username, trimmed, without a leading @', () => {
		expect(resolveSignalUsername('sigstack.99')).toBe('sigstack.99');
		expect(resolveSignalUsername('  @sigstack.99 ')).toBe('sigstack.99');
		expect(resolveSignalUsername(E2E_SIGNAL_USERNAME)).toBe(E2E_SIGNAL_USERNAME);
	});

	it('returns empty when missing or not a username', () => {
		expect(resolveSignalUsername(undefined)).toBe('');
		expect(resolveSignalUsername(null)).toBe('');
		expect(resolveSignalUsername('   ')).toBe('');
		expect(resolveSignalUsername('sigstack')).toBe('');
		expect(resolveSignalUsername('sigstack.9')).toBe('');
		expect(resolveSignalUsername('+15551234567')).toBe('');
		expect(resolveSignalUsername('https://signal.me/#eu/abc')).toBe('');
	});
});

describe('splitUsernameCopy', () => {
	it('splits around the placeholder', () => {
		expect(splitUsernameCopy('Search for {username}, then add it.')).toEqual([
			'Search for ',
			', then add it.'
		]);
	});

	it('appends the username when the placeholder is missing', () => {
		expect(splitUsernameCopy('Search for')).toEqual(['Search for ', '']);
	});
});
