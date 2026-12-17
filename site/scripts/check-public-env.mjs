// Fail a production site build when the bot's Signal username is missing, so the
// "Message Sigstack" fallback never silently degrades to generic copy.
// The share token (PUBLIC_SIGNAL_USERNAME_TOKEN) stays optional: without it the page
// tells people to search for the username instead of showing the button.
// Keep the pattern in step with resolveSignalUsername in src/lib/signalUsernameLink.ts.
const raw = (process.env.PUBLIC_SIGNAL_USERNAME ?? '').trim().replace(/^@/, '');
if (!/^[A-Za-z0-9_]{3,32}\.[0-9]{2,}$/.test(raw)) {
	console.error(
		"PUBLIC_SIGNAL_USERNAME must be set to the bot's Signal username (e.g. sigstack.99). " +
			'Set it as a GitHub Actions variable (Pages) or a Vercel environment variable.'
	);
	process.exit(1);
}
if (!(process.env.PUBLIC_SIGNAL_USERNAME_TOKEN ?? '').trim()) {
	console.warn(
		'PUBLIC_SIGNAL_USERNAME_TOKEN is not set: pages will say "search for ' +
			raw +
			'" instead of showing the Message button.'
	);
}
console.log(`Site public env OK (username ${raw}).`);
