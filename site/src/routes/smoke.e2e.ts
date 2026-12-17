import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { E2E_SIGNAL_USERNAME_LINK } from '../lib/signalUsernameLink';

async function expectNoHorizontalOverflow(page: import('@playwright/test').Page) {
	const overflow = await page.evaluate(
		() => document.documentElement.scrollWidth > window.innerWidth + 1
	);
	expect(overflow).toBe(false);
}

test.describe('smoke', () => {
	test('home loads with brand, path chooser, and CTAs', async ({ page }) => {
		await page.goto('./');
		await expect(
			page.getByRole('heading', {
				level: 1,
				name: 'Does your Signal group speak more than one language?'
			})
		).toBeVisible();
		await expect(
			page.getByText('Sigstack is a private translation bot for Signal groups', { exact: false })
		).toBeVisible();
		await expect(page.getByRole('figure', { name: /Example Signal group chat/ })).toBeVisible();
		await expect(page.getByRole('heading', { level: 2, name: 'Features' })).toBeVisible();
		await expect(page.getByText('Recommended', { exact: true })).toHaveCount(0);
		await expect(page.getByRole('link', { name: 'Get started' }).first()).toBeVisible();
		await expect(page.getByRole('link', { name: 'Features' }).first()).toBeVisible();
	});

	test('get started shows subscribe-link-invite-enable path', async ({ page }) => {
		await page.goto('./get-started/');
		await expect(page.getByRole('heading', { level: 1, name: 'Getting started' })).toBeVisible();
		await expect(page.getByText('Subscribe or redeem alpha', { exact: true })).toBeVisible();
		await expect(page.getByText('Link in Signal', { exact: true })).toBeVisible();
		await expect(page.getByText('Invite Sigstack', { exact: true })).toBeVisible();
		await expect(page.getByText('Enable the group', { exact: true })).toBeVisible();
		await expect(page.getByText('!help / !info')).toBeVisible();
		await expect(page.getByRole('link', { name: 'Plans' }).first()).toBeVisible();
	});

	test('features dropdown pins language threads section', async ({ page }) => {
		await page.goto('./');
		await page.setViewportSize({ width: 1200, height: 800 });
		const nav = page.getByRole('navigation', { name: 'Primary' });
		await nav.getByRole('button', { name: 'Features menu' }).click();
		await nav.getByRole('link', { name: 'Language Threads' }).click();
		await expect(page.getByRole('heading', { level: 3, name: 'Language Threads' })).toBeVisible();
		await expect(page).toHaveURL(/#language-threads/);
		// Arriving on a feature's anchor expands its details.
		await expect(page.locator('#language-threads details')).toHaveAttribute('open', '');
	});

	test('features language catalogs differ between threads and in-chat', async ({ page }) => {
		await page.goto('./');
		await page.locator('#language-threads summary').click();
		await page.locator('#in-chat summary').click();
		await expect(
			page.getByText('Different features, different language lists', { exact: false })
		).toHaveCount(2);
		await expect(page.locator('#lt-langs-feature')).toHaveValue('threads');
		await expect(page.locator('#lt-langs-title')).toBeVisible();
		await expect(page.getByText('32 languages').first()).toBeVisible();

		await expect(page.locator('#ic-langs-feature')).toHaveValue('inChatAuto');
		await expect(page.getByText('30 languages').first()).toBeVisible();
	});

	test('theme toggle flips data-theme', async ({ page }) => {
		await page.goto('./');
		await page.setViewportSize({ width: 1200, height: 800 });
		const html = page.locator('html');
		const initial = await html.getAttribute('data-theme');
		expect(initial === 'light' || initial === 'dark').toBe(true);
		const next = initial === 'dark' ? 'light' : 'dark';
		const label = initial === 'dark' ? 'Switch to light mode' : 'Switch to dark mode';
		await page.getByRole('button', { name: label }).click();
		await expect(html).toHaveAttribute('data-theme', next);
		const restoreLabel = next === 'dark' ? 'Switch to light mode' : 'Switch to dark mode';
		await page.getByRole('button', { name: restoreLabel }).click();
		await expect(html).toHaveAttribute('data-theme', initial!);
	});

	test('landing has no serious a11y violations', async ({ page }) => {
		await page.goto('./');
		const results = await new AxeBuilder({ page }).analyze();
		const serious = results.violations.filter((v) =>
			['serious', 'critical'].includes(v.impact ?? '')
		);
		expect(serious).toEqual([]);
	});

	test('features with details open have no serious a11y violations', async ({ page }) => {
		await page.goto('./');
		for (const id of ['in-chat', 'language-threads', 'transcription']) {
			await page.locator(`#${id} summary`).click();
		}
		const results = await new AxeBuilder({ page }).analyze();
		const serious = results.violations.filter((v) =>
			['serious', 'critical'].includes(v.impact ?? '')
		);
		expect(serious).toEqual([]);
	});

	test('privacy page loads trust sections', async ({ page }) => {
		await page.goto('./privacy/');
		await expect(page.getByRole('heading', { level: 1, name: 'Privacy and trust' })).toBeVisible();
		await expect(page.getByRole('heading', { level: 2, name: 'What is a TEE?' })).toBeVisible();
		await expect(page.getByRole('heading', { level: 2, name: 'Promise vs proof' })).toBeVisible();
		await expect(page.getByRole('link', { name: 'Privacy Policy' }).first()).toBeVisible();
	});

	test('plans page shows alpha and all-access packs', async ({ page }) => {
		await page.goto('./plans/');
		await expect(page.getByRole('heading', { level: 1, name: 'Plans' })).toBeVisible();
		await expect(
			page.getByRole('heading', { level: 2, name: 'Try Sigstack free with an alpha code' })
		).toBeVisible();
		await expect(page.getByRole('link', { name: 'Redeem alpha code' })).toBeVisible();
		await expect(page.getByRole('heading', { level: 2, name: 'All-access packs' })).toBeVisible();
		await expect(page.getByText('$10').first()).toBeVisible();
		await expect(page.getByText('$25').first()).toBeVisible();
		await expect(page.getByText('Up to 3 groups').first()).toBeVisible();
		await expect(page.getByText('Up to 10 groups').first()).toBeVisible();
		await expect(page.getByText('All-access · 3 groups')).toBeVisible();
		await expect(page.getByText('All-access · 10 groups')).toBeVisible();
		await expect(page.getByRole('button', { name: 'Subscribe' })).toHaveCount(2);
		await expect(page.getByRole('link', { name: 'Get started' }).first()).toBeVisible();
		await expect(page.locator('.footnote')).toContainText('Paid Subscribe opens Stripe Checkout');
		// CI/Pages builds without commerce URL show configure error (no network call).
		await page.getByRole('button', { name: 'Subscribe' }).first().click();
		await expect(page.getByRole('alert')).toContainText('PUBLIC_COMMERCE_API_BASE_URL');
	});

	test('checkout success shows link code and plan label', async ({ page }) => {
		await page.goto('./checkout/success/?code=test-code-1&plan=all-access-3');
		await expect(page.getByRole('heading', { level: 1, name: 'You are subscribed' })).toBeVisible();
		await expect(page.getByText('Plan purchased: All-access · 3 groups.')).toBeVisible();
		await expect(page.getByText('!link test-code-1')).toBeVisible();
		await expect(page.getByRole('button', { name: 'Copy command' })).toBeVisible();
		await expect(page.getByRole('link', { name: 'Message Sigstack' })).toHaveAttribute(
			'href',
			E2E_SIGNAL_USERNAME_LINK
		);
		await expect(page.getByRole('link', { name: 'Full setup steps' })).toBeVisible();
	});

	test('checkout success without code shows receipt fallback', async ({ page }) => {
		await page.goto('./checkout/success/');
		await expect(page.getByRole('heading', { level: 1, name: 'You are subscribed' })).toBeVisible();
		await expect(page.getByText('Stripe receipt email', { exact: false })).toBeVisible();
		await expect(page.getByText('!link', { exact: false })).toBeVisible();
		await expect(page.locator('.cmd-row')).toHaveCount(0);
	});

	test('plans page switches to yearly and shows the limited lifetime offer', async ({ page }) => {
		await page.goto('./plans/');
		const billing = page.getByRole('group', { name: 'Billing' });
		await expect(billing.getByRole('button', { name: 'Monthly' })).toHaveAttribute(
			'aria-pressed',
			'true'
		);
		await billing.getByRole('button', { name: /Yearly/ }).click();
		await expect(page.getByText('$100')).toBeVisible();
		await expect(page.getByText('$250')).toBeVisible();
		await expect(page.getByRole('button', { name: 'Subscribe yearly' })).toHaveCount(2);

		const lifetime = page.locator('section.lifetime');
		await expect(lifetime.getByText('Limited offer', { exact: true })).toBeVisible();
		await expect(
			lifetime.getByRole('heading', { level: 2, name: 'Lifetime access' })
		).toBeVisible();
		await expect(lifetime).toContainText('we may end it at any time');
		await expect(lifetime).toContainText('Final sale');
		await expect(lifetime.getByRole('button', { name: 'Buy lifetime access' })).toHaveCount(2);

		// Switching billing replays the cards' fade-in; check contrast once it has finished.
		await page.evaluate(() => Promise.all(document.getAnimations().map((a) => a.finished)));
		const results = await new AxeBuilder({ page }).analyze();
		const serious = results.violations.filter((v) =>
			['serious', 'critical'].includes(v.impact ?? '')
		);
		expect(serious).toEqual([]);
	});

	test('refund policy is linked from plans and the footer', async ({ page }) => {
		await page.goto('./plans/');
		await page.locator('.refund-summary').getByRole('link', { name: 'Refund Policy' }).click();
		await expect(page.getByRole('heading', { level: 1, name: 'Refund Policy' })).toBeVisible();
		await expect(page.getByRole('heading', { level: 2, name: 'When we do refund' })).toBeVisible();
		await page.goto('./');
		await page.getByRole('contentinfo').getByRole('link', { name: 'Refund Policy' }).click();
		await expect(page).toHaveURL(/\/refund-policy\/?$/);
		await expect(page.getByText('consumer law', { exact: false })).toHaveCount(0);
	});

	test('home page has the explainer video with captions', async ({ page, request }) => {
		await page.goto('./');
		const video = page.locator('#video video');
		await expect(video).toBeVisible();
		await expect(page.getByRole('heading', { level: 2, name: 'See how it works' })).toBeVisible();
		for (const sel of ['source', 'track[kind="captions"]']) {
			const src = await video.locator(sel).getAttribute('src');
			expect((await request.get(new URL(src!, page.url()).href)).ok()).toBe(true);
		}
		await expect(page.getByText('Can I get a refund?')).toHaveCount(0);
	});

	test('checkout cancel returns to plans', async ({ page }) => {
		await page.goto('./checkout/cancel/');
		await expect(page.getByRole('heading', { level: 1, name: 'Checkout canceled' })).toBeVisible();
		await expect(page.getByText('No charge was made', { exact: false })).toBeVisible();
		await page.getByRole('link', { name: 'Back to Plans' }).click();
		await expect(page.getByRole('heading', { level: 1, name: 'Plans' })).toBeVisible();
	});

	test('alpha claim page accepts code and shows the one-step group command', async ({ page }) => {
		await page.goto('./alpha/');
		await expect(page.getByRole('heading', { level: 1, name: 'Alpha' })).toBeVisible();
		await expect(page.getByRole('link', { name: 'See paid plans' })).toHaveCount(0);
		await page.getByLabel('Alpha code').fill('alpha-demo-9');
		await page.getByRole('button', { name: 'Continue' }).click();
		await expect(page).toHaveURL(/\/alpha\/?$/);
		await expect(page).not.toHaveURL(/code=/);
		await expect(page.getByLabel('Alpha code')).toBeVisible();
		await expect(page.getByText('!enable-sigstack alpha-demo-9')).toBeVisible();
		await expect(page.getByText('!link', { exact: false })).toHaveCount(0);
		await expect(page.getByRole('button', { name: 'Copy command' })).toBeVisible();
		await expect(page.getByRole('button', { name: 'Copy command' })).not.toHaveText(/Copy command/);
		await expect(page.getByRole('link', { name: 'Open Sigstack in Signal' })).toHaveAttribute(
			'href',
			E2E_SIGNAL_USERNAME_LINK
		);
		await expect(page.getByRole('link', { name: 'Full setup steps' })).toHaveCount(0);
		await expect(
			page.getByRole('heading', { name: 'Turn on Sigstack in your group' })
		).toBeVisible();
		await expect(page.getByText('DM', { exact: false })).toHaveCount(0);
		await expect(page.locator('.link-steps')).toHaveCount(0);
	});

	test('alpha shared ?code= hydrates link instructions', async ({ page }) => {
		await page.goto('./alpha/?code=shared-token');
		await expect(page.getByLabel('Alpha code')).toHaveValue('shared-token');
		await expect(page.getByText('!enable-sigstack shared-token')).toBeVisible();
		await expect(page.getByRole('button', { name: 'Copy command' })).toBeVisible();
		await expect(page.getByRole('link', { name: 'See paid plans' })).toHaveCount(0);
		await expect(page.getByRole('link', { name: 'Full setup steps' })).toHaveCount(0);
	});

	test('alpha empty submit shows validation without navigating', async ({ page }) => {
		await page.goto('./alpha/');
		await page.getByRole('button', { name: 'Continue' }).click();
		await expect(page.getByRole('alert')).toContainText('Enter an alpha code');
		await expect(page).toHaveURL(/\/alpha\/?$/);
	});

	test('checkout success has no serious a11y violations', async ({ page }) => {
		await page.goto('./checkout/success/?code=a11y-code&plan=bundle-group');
		const results = await new AxeBuilder({ page }).analyze();
		const serious = results.violations.filter((v) =>
			['serious', 'critical'].includes(v.impact ?? '')
		);
		expect(serious).toEqual([]);
	});

	test('alpha page has no serious a11y violations', async ({ page }) => {
		await page.goto('./alpha/');
		const results = await new AxeBuilder({ page }).analyze();
		const serious = results.violations.filter((v) =>
			['serious', 'critical'].includes(v.impact ?? '')
		);
		expect(serious).toEqual([]);
	});

	test('footer links to a privacy policy with the contact email', async ({ page }) => {
		await page.goto('./');
		const footer = page.getByRole('contentinfo');
		await expect(footer.getByRole('link', { name: /contact@bread\.coop/ })).toBeVisible();
		await footer.getByRole('link', { name: 'Privacy Policy' }).click();
		await expect(page.getByRole('heading', { level: 1, name: 'Privacy Policy' })).toBeVisible();
		await expect(
			page.getByRole('heading', { level: 2, name: 'Your choices and rights' })
		).toBeVisible();
		await expect(page.getByText('contact@bread.coop').first()).toBeVisible();
	});

	test('home faq answers what a TEE is', async ({ page }) => {
		await page.goto('./');
		const faq = page.locator('#faq');
		await expect(
			faq.getByRole('heading', { level: 2, name: 'Frequently asked questions' })
		).toBeVisible();
		await faq.getByText('What is a TEE?', { exact: true }).click();
		await expect(
			faq.getByText('Trusted Execution Environment (TEE) is a locked-off area', { exact: false })
		).toBeVisible();
	});

	test('nav FAQ link jumps to the home faq', async ({ page }) => {
		await page.goto('./privacy/');
		await page.setViewportSize({ width: 1200, height: 800 });
		await page
			.getByRole('navigation', { name: 'Primary' })
			.getByRole('link', { name: 'FAQ' })
			.click();
		await expect(page).toHaveURL(/#faq$/);
		await expect(page.locator('#faq')).toBeInViewport();
	});

	test('privacy page has no serious a11y violations', async ({ page }) => {
		await page.goto('./privacy/');
		const results = await new AxeBuilder({ page }).analyze();
		const serious = results.violations.filter((v) =>
			['serious', 'critical'].includes(v.impact ?? '')
		);
		expect(serious).toEqual([]);
	});

	test('home with features open, and privacy, have no horizontal overflow at desktop', async ({
		page
	}) => {
		await page.setViewportSize({ width: 1200, height: 800 });
		await page.goto('./');
		await expectNoHorizontalOverflow(page);
		for (const id of ['in-chat', 'language-threads', 'transcription']) {
			await page.locator(`#${id} summary`).click();
		}
		await expectNoHorizontalOverflow(page);
		await page.goto('./privacy/');
		await expectNoHorizontalOverflow(page);
	});

	test('language menu moves to the Spanish and French addresses, translated', async ({ page }) => {
		await page.goto('./privacy/');
		await page.setViewportSize({ width: 1200, height: 800 });
		await page.getByRole('button', { name: 'Language' }).click();
		await page.getByRole('link', { name: 'Español' }).click();
		await expect(page).toHaveURL(/\/es\/privacy\/?$/);
		await expect(page.locator('html')).toHaveAttribute('lang', 'es');
		await expect(page.getByRole('heading', { level: 1 })).not.toHaveText('Privacy and trust');
		const nav = page.getByRole('navigation', { name: 'Primary' });
		await expect(nav.getByRole('link', { name: 'Planes' })).toHaveAttribute('href', /\/es\/plans/);

		await page.goto('./fr/');
		await expect(page.locator('html')).toHaveAttribute('lang', 'fr');
		await expect(page.getByRole('heading', { level: 1 })).not.toHaveText(
			'Does your Signal group speak more than one language?'
		);
		const results = await new AxeBuilder({ page }).analyze();
		const serious = results.violations.filter((v) =>
			['serious', 'critical'].includes(v.impact ?? '')
		);
		expect(serious).toEqual([]);
	});
});

test.describe('smoke mobile', () => {
	test.use({ viewport: { width: 390, height: 844 } });

	test('drawer opens and feature anchors navigate', async ({ page }) => {
		await page.goto('./');
		await expect(
			page.getByRole('heading', {
				level: 1,
				name: 'Does your Signal group speak more than one language?'
			})
		).toBeVisible();
		await expectNoHorizontalOverflow(page);

		await page.getByRole('button', { name: 'Open menu' }).click();
		const nav = page.getByRole('navigation', { name: 'Primary' });
		await expect(nav).toBeVisible();
		await nav.getByRole('link', { name: 'Language Threads' }).click();
		await expect(page.getByRole('heading', { level: 3, name: 'Language Threads' })).toBeVisible();
		await expect(page).toHaveURL(/#language-threads/);
	});

	test('theme toggle works from mobile drawer', async ({ page }) => {
		await page.goto('./');
		await page.getByRole('button', { name: 'Open menu' }).click();
		const html = page.locator('html');
		const initial = await html.getAttribute('data-theme');
		expect(initial === 'light' || initial === 'dark').toBe(true);
		const next = initial === 'dark' ? 'light' : 'dark';
		const label = initial === 'dark' ? 'Switch to light mode' : 'Switch to dark mode';
		await page.getByRole('button', { name: label }).click();
		await expect(html).toHaveAttribute('data-theme', next);
	});

	test('home language threads details show stacked diagram and command list without overflow', async ({
		page
	}) => {
		await page.goto('./');
		await page.locator('#language-threads summary').click();
		await expect(page.getByRole('heading', { level: 3, name: 'Language Threads' })).toBeVisible();
		await expect(page.locator('.layout-narrow')).toBeVisible();
		await expect(page.locator('.layout-wide')).toBeHidden();
		await expectNoHorizontalOverflow(page);

		await page.getByRole('button', { name: 'command list' }).first().click();
		await expect(page.getByRole('region', { name: 'command list' }).first()).toBeVisible();
		await expectNoHorizontalOverflow(page);

		const results = await new AxeBuilder({ page }).analyze();
		const serious = results.violations.filter((v) =>
			['serious', 'critical'].includes(v.impact ?? '')
		);
		expect(serious).toEqual([]);
	});
});
