/**
 * Assemble Message Sigstack href from PUBLIC_SIGNAL_USERNAME_TOKEN.
 * Empty when unset/invalid — LinkInSignal shows the missing-link copy.
 * Set via site/.env (local), GH Actions var (Pages), or Playwright webServer env (e2e).
 * Token only — never a full URL (dotenv would truncate at `#`).
 */
export const SIGNAL_USERNAME_LINK_PREFIX = 'https://signal.me/#eu/';

export function resolveSignalUsernameLink(fromEnv?: string | null): string {
	const token = fromEnv?.trim() ?? '';
	if (!token) return '';
	if (token.includes('#') || token.includes('/') || /^https?:/i.test(token)) return '';
	if (token === 'YOUR_USERNAME_TOKEN_HERE') return '';
	return `${SIGNAL_USERNAME_LINK_PREFIX}${token}`;
}

/**
 * The bot's Signal username from PUBLIC_SIGNAL_USERNAME (e.g. `sigstack.99`), for the
 * "search for <username>" fallback when no share token is set. Empty when unset or not
 * shaped like a Signal username (nickname, dot, at least two digits); a leading `@` is dropped.
 */
export function resolveSignalUsername(fromEnv?: string | null): string {
	const username = (fromEnv?.trim() ?? '').replace(/^@/, '');
	return /^[A-Za-z0-9_]{3,32}\.[0-9]{2,}$/.test(username) ? username : '';
}

/**
 * Split copy around its `{username}` placeholder so the page can emphasize the username.
 * Copy without the placeholder comes back whole, with the username after it.
 */
export function splitUsernameCopy(copy: string): [before: string, after: string] {
	const at = copy.indexOf('{username}');
	if (at === -1) return [`${copy} `, ''];
	return [copy.slice(0, at), copy.slice(at + '{username}'.length)];
}

/** Fake username for Playwright only — not a real bot. */
export const E2E_SIGNAL_USERNAME = 'sigstack_e2e.01';

/** Fake share token for Playwright only — not a real bot. */
export const E2E_SIGNAL_USERNAME_TOKEN = 'e2e-test-username-token';

/** Assembled href for Playwright assertions. */
export const E2E_SIGNAL_USERNAME_LINK = `${SIGNAL_USERNAME_LINK_PREFIX}${E2E_SIGNAL_USERNAME_TOKEN}`;
