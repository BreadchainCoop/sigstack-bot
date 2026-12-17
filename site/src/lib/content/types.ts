export type CommandRow = { command: string; where: string; effect: string };

export type Step = { title: string; body: string };

export type PlanOffer = {
	/** Stripe / commerce `plan_sku` (e.g. all-access-3). */
	id: string;
	name: string;
	/** Short badge under the name (e.g. "Up to 3 groups"). */
	badge: string;
	blurb: string;
	priceLabel: string;
	period: string;
	ctaLabel: string;
	/** Visual emphasis on the larger pack. */
	featured?: boolean;
};

export type SiteContent = {
	meta: {
		siteName: string;
		tagline: string;
		description: string;
	};
	pages: {
		home: {
			title: string;
			lead: string;
			notChat: string;
		};
		features: {
			title: string;
			lead: string;
			/** `blurb` is the short summary; `lead` is shown when the section is opened. */
			sections: { id: string; title: string; blurb: string; lead: string }[];
		};
		privacy: {
			title: string;
			lead: string;
			sections: { id: string; title: string; lead: string }[];
		};
		faq: {
			title: string;
			lead: string;
			/** Answers are paragraphs; text inside backticks renders as code. */
			groups: { id: string; title: string; items: { q: string; a: string[] }[] }[];
		};
		getStarted: {
			title: string;
			lead: string;
			eyebrow: string;
			steps: Step[];
			hubCommandsHeading: string;
			hubCommands: CommandRow[];
		};
		plans: {
			title: string;
			lead: string;
			alphaBand: {
				eyebrow: string;
				title: string;
				lead: string;
				ctaLabel: string;
			};
			paid: {
				eyebrow: string;
				title: string;
				lead: string;
				note: string;
				offers: PlanOffer[];
				/** Same packs billed once a year; ids end in `-yearly`. */
				yearlyOffers: PlanOffer[];
				/** Monthly / yearly switch above the packs. */
				billing: { label: string; monthly: string; yearly: string; yearlyNote: string };
				/** One line under the packs; the link to the Refund Policy follows it. */
				refundSummary: string;
				refundLinkLabel: string;
				/** Button label while the Checkout Session request is in flight. */
				ctaLoadingLabel: string;
				/** Shown when PUBLIC_COMMERCE_API_BASE_URL is unset. */
				checkoutNotConfigured: string;
				/** Fallback when the commerce API returns a non-OK response. */
				checkoutFailed: string;
			};
			/** The one-time lifetime plan, sold for a limited time only. */
			lifetime: {
				eyebrow: string;
				title: string;
				lead: string;
				terms: string;
				offers: PlanOffer[];
			};
			footnote: string;
		};
		checkoutSuccess: {
			title: string;
			lead: string;
			eyebrow: string;
			planPurchased: string;
			planPurchasedGeneric: string;
			linkHeading: string;
			linkBody: string;
			copyLabel: string;
			copyDoneLabel: string;
			messageCta: string;
			signalLinkMissing: string;
			/** Shown instead of the Message button when only the username is configured; `{username}` is replaced. */
			signalSearchUsername: string;
			missingCode: string;
			portalCta: string;
			portalComingSoon: string;
			getStartedCta: string;
		};
		checkoutCancel: {
			title: string;
			lead: string;
			eyebrow: string;
			plansCta: string;
			getStartedCta: string;
		};
		alpha: {
			title: string;
			lead: string;
			eyebrow: string;
			codeLabel: string;
			codePlaceholder: string;
			submitLabel: string;
			errorEmpty: string;
			errorTooLong: string;
			linkHeading: string;
			linkBody: string;
			copyLabel: string;
			copyDoneLabel: string;
			messageCta: string;
			signalLinkMissing: string;
			/** Shown instead of the Message button when only the username is configured; `{username}` is replaced. */
			signalSearchUsername: string;
			enableNext: string;
		};
	};
	/** Interface text that sits around the page content. Backticks mark commands. */
	ui: {
		trustLabel: string;
		trust: { title: string; body: string }[];
		/** "{feature}" is replaced with the feature's name. */
		moreAbout: string;
		/** The explainer video section. `languageNote` is empty when the page matches the video's language. */
		video: {
			title: string;
			lead: string;
			languageNote: string;
			label: string;
			captionsLabel: string;
		};
		chatDemo: {
			caption: string;
			groupMeta: string;
			voiceMessage: string;
			voiceQuote: string;
			transcriptLabel: string;
		};
		catalog: {
			calloutTitle: string;
			calloutBody: string;
			showFor: string;
			/** "{count}" is replaced with the number of languages. */
			count: string;
			inSignal: string;
			/** "{feature}" is replaced with the selected feature's label. */
			listLabel: string;
			features: Record<'threads' | 'inChatAuto' | 'manual', { label: string; hint: string }>;
		};
	};
	legalPrivacy: {
		title: string;
		updated: string;
		/** `body` is one paragraph or several; `items` renders as a bulleted list after it. */
		sections: { title: string; body?: string | string[]; items?: string[] }[];
	};
	legalRefund: {
		title: string;
		updated: string;
		sections: { title: string; body?: string | string[]; items?: string[] }[];
	};
	legalTerms: {
		title: string;
		updated: string;
		sections: { title: string; body: string }[];
	};
};
