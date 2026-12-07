#!/usr/bin/env node
/**
 * Seed the Creem catalog: one product per plan SKU, monthly and yearly
 * subscriptions plus the one-time lifetime offer.
 *
 * Usage:
 *   CREEM_API_KEY=creem_test_... node scripts/creem-seed-catalog.mjs
 *   CREEM_API_KEY=creem_... node scripts/creem-seed-catalog.mjs --live
 *
 * Re-running is safe: existing products are matched by plan SKU (stored as
 * the product's external_id) or by name, and reused. Prints the
 * CREEM_PRODUCT_* lines for docker/.env. Never commit an API key; product IDs
 * are not secrets.
 */

const live = process.argv.includes('--live');
const key = process.env.CREEM_API_KEY?.trim();
if (!key) {
	console.error('CREEM_API_KEY is required.');
	process.exit(1);
}
const isTestKey = key.startsWith('creem_test_');
if (live ? isTestKey || !key.startsWith('creem_') : !isTestKey) {
	console.error(
		live
			? 'Refusing to run: --live needs a live creem_ key (not creem_test_).'
			: 'Refusing to run: use a creem_test_ key, or pass --live with a live key.'
	);
	process.exit(1);
}
const API = live ? 'https://api.creem.io/v1' : 'https://test-api.creem.io/v1';

/**
 * `period` is Creem's billing_period; `once` is a one-time product (the
 * limited lifetime offer). `envKey` is the docker/.env variable.
 */
const PACKS = [
	{ planSku: 'all-access-3', name: 'Sigstack · 3 groups · monthly', price: 1000, maxGroups: 3, period: 'every-month', envKey: 'CREEM_PRODUCT_ALL_ACCESS_3' },
	{ planSku: 'all-access-10', name: 'Sigstack · 10 groups · monthly', price: 2500, maxGroups: 10, period: 'every-month', envKey: 'CREEM_PRODUCT_ALL_ACCESS_10' },
	{ planSku: 'all-access-3-yearly', name: 'Sigstack · 3 groups · yearly', price: 10000, maxGroups: 3, period: 'every-year', envKey: 'CREEM_PRODUCT_ALL_ACCESS_3_YEARLY' },
	{ planSku: 'all-access-10-yearly', name: 'Sigstack · 10 groups · yearly', price: 25000, maxGroups: 10, period: 'every-year', envKey: 'CREEM_PRODUCT_ALL_ACCESS_10_YEARLY' },
	{ planSku: 'lifetime-3', name: 'Sigstack · 3 groups · lifetime (limited offer)', price: 29900, maxGroups: 3, period: 'once', envKey: 'CREEM_PRODUCT_LIFETIME_3' },
	{ planSku: 'lifetime-10', name: 'Sigstack · 10 groups · lifetime (limited offer)', price: 74900, maxGroups: 10, period: 'once', envKey: 'CREEM_PRODUCT_LIFETIME_10' }
];

/** @param {(typeof PACKS)[number]} pack */
function amountLabel(pack) {
	const dollars = `$${(pack.price / 100).toFixed(0)}`;
	if (pack.period === 'every-month') return `${dollars}/mo`;
	if (pack.period === 'every-year') return `${dollars}/yr`;
	return `${dollars} once`;
}

/**
 * @param {string} method
 * @param {string} path
 * @param {unknown} [body]
 */
async function creem(method, path, body) {
	const res = await fetch(`${API}${path}`, {
		method,
		headers: { 'x-api-key': key, 'Content-Type': 'application/json' },
		body: body === undefined ? undefined : JSON.stringify(body)
	});
	const text = await res.text();
	if (!res.ok) throw new Error(`${method} ${path} failed (${res.status}): ${text.slice(0, 500)}`);
	return text ? JSON.parse(text) : null;
}

/** Every product on the account, across pages. */
async function listProducts() {
	/** @type {any[]} */
	const all = [];
	for (let page = 1; page <= 20; page++) {
		const res = await creem('GET', `/products/search?page_number=${page}&page_size=100`);
		const items = Array.isArray(res) ? res : (res?.items ?? []);
		all.push(...items);
		const next = res?.pagination?.next_page;
		if (!items.length || !next) break;
	}
	return all;
}

/** @param {(typeof PACKS)[number]} pack */
function productBody(pack) {
	const once = pack.period === 'once';
	return {
		name: pack.name,
		description: `Sigstack translation and transcription for up to ${pack.maxGroups} Signal groups.`,
		price: pack.price,
		currency: 'USD',
		billing_type: once ? 'onetime' : 'recurring',
		// Creem rejects billing_period on one-time products.
		...(once ? {} : { billing_period: pack.period }),
		tax_mode: 'exclusive',
		tax_category: 'saas',
		external_id: pack.planSku,
		metadata: { plan_sku: pack.planSku, max_groups: String(pack.maxGroups) }
	};
}

const existing = await listProducts();
/** @type {string[]} */
const lines = [];
for (const pack of PACKS) {
	const found = existing.find(
		(p) => p?.external_id === pack.planSku || p?.metadata?.plan_sku === pack.planSku || p?.name === pack.name
	);
	const product = found ?? (await creem('POST', '/products', productBody(pack)));
	console.error(`${found ? 'reused ' : 'created'} ${pack.planSku.padEnd(22)} ${amountLabel(pack).padEnd(10)} ${product.id}`);
	lines.push(`${pack.envKey}=${product.id}`);
}

console.error(`\n${live ? 'LIVE' : 'Test'} mode. Add these to docker/.env (or the Phala env):\n`);
console.log(lines.join('\n'));
