import type { SiteContent } from '$lib/content/types';

/** Soft cap so junk query strings are not rendered into the page. */
export const LINK_CODE_MAX_LENGTH = 128;

/**
 * Read and sanitize `?code=` from a landing URL.
 * Returns null when missing, blank, or over the soft max length.
 */
export function readLinkCode(url: URL): string | null {
	const raw = url.searchParams.get('code');
	if (raw == null) return null;
	const code = raw.trim();
	if (!code) return null;
	if (code.length > LINK_CODE_MAX_LENGTH) return null;
	return code;
}

/**
 * Map a plan SKU / offer id from `?plan=` to a display name from site content.
 */
export function planLabelFromSku(sku: string | null, content: SiteContent): string | null {
	if (!sku) return null;
	const id = sku.trim();
	if (!id) return null;

	const plans = content.pages.plans;
	const offer = [...plans.paid.offers, ...plans.paid.yearlyOffers, ...plans.lifetime.offers].find(
		(o) => o.id === id
	);
	if (!offer) return null;
	const yearly = plans.paid.yearlyOffers.includes(offer);
	return yearly ? `${offer.name} · ${plans.paid.billing.yearly}` : offer.name;
}

/** Format the Signal command shown on the checkout success landing. */
export function linkCommand(code: string): string {
	return `!link ${code}`;
}

/** Format the one-step group command shown on the alpha landing: links the code and enables the group. */
export function enableCommand(code: string): string {
	return `!enable-sigstack ${code}`;
}

/**
 * Copy a Signal command to the clipboard.
 * Returns false when Clipboard API is unavailable or write fails.
 */
export async function copyCommand(command: string): Promise<boolean> {
	if (typeof navigator === 'undefined' || !navigator.clipboard?.writeText) {
		return false;
	}
	try {
		await navigator.clipboard.writeText(command);
		return true;
	} catch {
		return false;
	}
}
