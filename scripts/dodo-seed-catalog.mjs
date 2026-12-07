#!/usr/bin/env node
/**
 * Seed the Dodo Payments catalog: one product per plan SKU (Dodo fixes the
 * pricing model per product), monthly and yearly subscriptions plus the
 * one-time lifetime offer.
 *
 * Usage:
 *   DODO_API_KEY=dodo_test_... node scripts/dodo-seed-catalog.mjs
 *   DODO_API_KEY=dodo_live_... node scripts/dodo-seed-catalog.mjs --live
 *
 * Re-running is safe: products are matched by name and reused. Prints the
 * DODO_PRODUCT_* lines for docker/.env. Never commit an API key; product IDs
 * are not secrets.
 */

const live = process.argv.includes('--live');
const key = process.env.DODO_API_KEY?.trim();
if (!key) {
	console.error('DODO_API_KEY is required.');
	process.exit(1);
}
const expectedPrefix = live ? 'dodo_live_' : 'dodo_test_';
if (!key.startsWith(expectedPrefix)) {
	console.error(
		live
			? 'Refusing to run: --live needs a dodo_live_ key.'
			: 'Refusing to run: use a dodo_test_ key, or pass --live with a dodo_live_ key.'
	);
	process.exit(1);
}
const API = live ? 'https://live.dodopayments.com' : 'https://test.dodopayments.com';

/**
 * `interval` is the billing interval (`Month` / `Year`); `null` is a one-time
 * product (the limited lifetime offer). `envKey` is the docker/.env variable.
 */
const PACKS = [
	{ planSku: 'all-access-3', name: 'Sigstack · 3 groups · monthly', price: 1000, maxGroups: 3, interval: 'Month', envKey: 'DODO_PRODUCT_ALL_ACCESS_3' },
	{ planSku: 'all-access-10', name: 'Sigstack · 10 groups · monthly', price: 2500, maxGroups: 10, interval: 'Month', envKey: 'DODO_PRODUCT_ALL_ACCESS_10' },
	{ planSku: 'all-access-3-yearly', name: 'Sigstack · 3 groups · yearly', price: 10000, maxGroups: 3, interval: 'Year', envKey: 'DODO_PRODUCT_ALL_ACCESS_3_YEARLY' },
	{ planSku: 'all-access-10-yearly', name: 'Sigstack · 10 groups · yearly', price: 25000, maxGroups: 10, interval: 'Year', envKey: 'DODO_PRODUCT_ALL_ACCESS_10_YEARLY' },
	{ planSku: 'lifetime-3', name: 'Sigstack · 3 groups · lifetime (limited offer)', price: 29900, maxGroups: 3, interval: null, envKey: 'DODO_PRODUCT_LIFETIME_3' },
	{ planSku: 'lifetime-10', name: 'Sigstack · 10 groups · lifetime (limited offer)', price: 74900, maxGroups: 10, interval: null, envKey: 'DODO_PRODUCT_LIFETIME_10' }
];

/** @param {(typeof PACKS)[number]} pack */
function priceFor(pack) {
	const common = { price: pack.price, currency: 'USD', discount: 0, purchasing_power_parity: false, tax_inclusive: false };
	if (!pack.interval) return { type: 'one_time_price', ...common };
	return {
		type: 'recurring_price',
		...common,
		payment_frequency_count: 1,
		payment_frequency_interval: pack.interval,
		// The subscription's total term, not its billing cycle. 20 years is
		// Dodo's recommended value for plans that renew until cancelled.
		subscription_period_count: 20,
		subscription_period_interval: 'Year',
		trial_period_days: 0
	};
}

/** @param {(typeof PACKS)[number]} pack */
function amountLabel(pack) {
	const dollars = `$${(pack.price / 100).toFixed(0)}`;
	if (pack.interval === 'Month') return `${dollars}/mo`;
	if (pack.interval === 'Year') return `${dollars}/yr`;
	return `${dollars} once`;
}

/**
 * @param {string} method
 * @param {string} path
 * @param {unknown} [body]
 */
async function dodo(method, path, body) {
	const res = await fetch(`${API}${path}`, {
		method,
		headers: { Authorization: `Bearer ${key}`, 'Content-Type': 'application/json' },
		body: body === undefined ? undefined : JSON.stringify(body)
	});
	const text = await res.text();
	if (!res.ok) throw new Error(`Dodo ${method} ${path} (${res.status}): ${text.slice(0, 500)}`);
	return text ? JSON.parse(text) : {};
}

async function existingProducts() {
	/** @type {Map<string, string>} */
	const byName = new Map();
	for (let page = 0; page < 20; page++) {
		const res = await dodo('GET', `/products?page_size=100&page_number=${page}&archived=false`);
		const items = res.items ?? [];
		for (const p of items) if (p.name && p.product_id) byName.set(p.name, p.product_id);
		if (items.length < 100) break;
	}
	return byName;
}

const existing = await existingProducts();
const rows = [];
for (const pack of PACKS) {
	let productId = existing.get(pack.name);
	if (productId) {
		console.log(`= ${pack.planSku}: reusing ${productId}`);
	} else {
		const created = await dodo('POST', '/products', {
			name: pack.name,
			description: `Sigstack all-access for up to ${pack.maxGroups} Signal groups.`,
			tax_category: 'saas',
			price: priceFor(pack),
			metadata: { plan_sku: pack.planSku, max_groups: String(pack.maxGroups) }
		});
		productId = created.product_id;
		console.log(`+ ${pack.planSku}: created ${productId}`);
	}
	rows.push({ ...pack, productId });
}

console.log(`\n${live ? 'Live' : 'Test'} catalog:\n`);
for (const r of rows) console.log(`  ${r.planSku.padEnd(22)} ${amountLabel(r).padEnd(10)} ${r.productId}`);
console.log('\ndocker/.env:\n');
console.log(`DODO_ENVIRONMENT=${live ? 'live_mode' : 'test_mode'}`);
for (const r of rows) console.log(`${r.envKey}=${r.productId}`);
