import type { SiteContent } from './types';

/** Monthly prices, shared by the Plans offers and the FAQ so they cannot drift. */
const PRICE_3_GROUPS = '$10';
const PRICE_10_GROUPS = '$25';
const PRICE_3_GROUPS_YEARLY = '$100';
const PRICE_10_GROUPS_YEARLY = '$250';
const PRICE_3_GROUPS_LIFETIME = '$299';
const PRICE_10_GROUPS_LIFETIME = '$749';

export const en: SiteContent = {
	meta: {
		siteName: 'Sigstack',
		tagline: 'Private translation for Signal groups',
		description:
			'Sigstack is a private translation bot for Signal group chats. It auto-translates messages, gives each language its own thread, and turns voice messages into text, inside sealed hardware.'
	},
	pages: {
		home: {
			title: 'Does your Signal group speak more than one language?',
			lead: 'Sigstack is a private translation bot for Signal groups. It translates the chat in real time, gives each language its own thread, and turns voice messages into text, all inside sealed hardware the cloud host cannot read.',
			notChat:
				'Sigstack is not a chatbot. It translates and transcribes inside Signal, so organizers can run multilingual groups without leaving the app.'
		},
		features: {
			title: 'Features',
			lead: 'Pick the shape that fits your Signal group. In-chat Translation stays in one bilingual chat with quote-replies; Language Threads keep a multilingual hub with per-language lanes; Transcription turns voice notes into text. Threads and In-chat auto cannot run at the same time—choose one translation mode—while voice can compose with either.',
			sections: [
				{
					id: 'in-chat',
					title: 'In-chat Translation',
					blurb:
						'Stay in one bilingual group. The bot quote-replies with the other language in the same thread.',
					lead: 'For a bilingual campaign or mutual-aid group that wants to stay in one Signal chat, the bot quote-replies each message in the other language. Monolingual members keep up in-thread—no sidecar groups, no dual-posting by organizers. Auto-translate supports 30 detectable languages (!list-langs-in-chat); quote !translate can target any Language Threads language (!list-langs).'
				},
				{
					id: 'language-threads',
					title: 'Language Threads',
					blurb:
						'Multilingual main chat plus one sidecar group per language. Best default for multilingual organizing.',
					lead: 'Keep one multilingual Signal group as the hub for your campaign or mutual-aid circle, and give each language its own lane. Organizers and bilingual members post in main; people who prefer Spanish, English, Basque, Swahili, or another language join a Language Thread and read and reply in that language—without anyone dual-posting by hand. Language Threads supports 32 languages (!list-langs)—more than in-chat auto-translate.'
				},
				{
					id: 'transcription',
					title: 'Transcription',
					blurb: 'Turn voice notes into text in-group. Pairs with either translation mode.',
					lead: 'When someone sends a voice note, the bot can post a text transcript so people who cannot listen still follow the action. Opt in for auto, or quote a note to transcribe once; transcripts work in the same groups as your translation products.'
				}
			]
		},
		privacy: {
			title: 'Privacy and trust',
			lead: 'Sigstack runs in a Trusted Execution Environment (TEE): sealed hardware that the cloud host cannot read. Privacy is enforced by the chip, not by a policy alone.',
			sections: [
				{
					id: 'what-is-a-tee',
					title: 'What is a TEE?',
					lead: 'A TEE, or Trusted Execution Environment, is a locked region inside the server’s processor. Code and messages inside it stay encrypted in memory by the chip itself, so the company running the server cannot look inside.'
				},
				{
					id: 'how-sigstack',
					title: 'How Sigstack uses it',
					lead: 'One Signal number in one TEE. Text and voice are decrypted only inside it. Translation and transcription also run on sealed hardware, and voice messages leave only as audio with Signal metadata removed.'
				},
				{
					id: 'promise-vs-proof',
					title: 'Promise vs proof',
					lead: 'Many services ask you to trust a privacy policy. We use hardware isolation you can challenge in Signal with !verify.'
				},
				{
					id: 'limits',
					title: 'Limits',
					lead: 'Group members still see every post, including Sigstack’s replies. Operators can see metadata such as timing, message sizes and phone numbers, but not content. The translation and transcription service processes message text and audio to do its job. !verify proves which code Sigstack runs; it does not cover the translation service’s own code. Full detail is in the Privacy Policy.'
				}
			]
		},
		faq: {
			title: 'Frequently asked questions',
			lead: 'How Sigstack works, what it costs, and how sealed hardware keeps your group’s messages private.',
			groups: [
				{
					id: 'basics',
					title: 'The basics',
					items: [
						{
							q: 'What is Sigstack?',
							a: [
								'Sigstack is a bot you add to a Signal group. It translates messages so people who speak different languages can follow the same conversation, and it turns voice messages into text.',
								'It runs inside sealed hardware, so the company hosting the server cannot read your messages.'
							]
						},
						{
							q: 'Is Sigstack a chatbot?',
							a: [
								'No. You don’t have conversations with it. It only acts on the features your group turns on: translating messages, running Language Threads and transcribing voice messages. Commands like `!help` show its menus.'
							]
						},
						{
							q: 'How does the translation work?',
							a: [
								'Sigstack sends each message to machine translation and speech-recognition models. Those models also run on sealed hardware, and voice messages have their Signal metadata removed before they are transcribed.',
								'Machine translation can make mistakes, especially with slang, names and very short messages. For anything important, check with the person who wrote it.'
							]
						},
						{
							q: 'What’s the difference between in-chat translation and Language Threads?',
							a: [
								'In-chat translation keeps everyone in one group. Sigstack replies to each message with a translation, quoting the original. Turn it on for the whole group with `!translate-all-on es en`, or just for your own messages with `!translate-me-on`.',
								'Language Threads keep your main group as the hub and give each language its own side group. Someone who prefers Spanish sends `!translate-me-thread es`, reads everything in Spanish there, and their replies go back to the main group translated.',
								'A group uses one or the other, not both. Voice transcription works with either.'
							]
						},
						{
							q: 'Which languages are supported?',
							a: [
								'Language Threads support 32 languages, and in-chat auto-translation supports 30. Send `!list-langs` or `!list-langs-in-chat` in Signal for the current lists, or see Features above.'
							]
						},
						{
							q: 'How does voice transcription work?',
							a: [
								'It’s off until you turn it on. Send `!transcribe-on` to transcribe every voice message in the group, or quote a single voice message and send `!transcribe`. The text appears as a reply under the voice message.'
							]
						}
					]
				},
				{
					id: 'setup',
					title: 'Getting set up',
					items: [
						{
							q: 'How do I add Sigstack to my group?',
							a: [
								'Subscribe on the Plans page. Send `!link` and your code to Sigstack in a direct message, invite Sigstack to your Signal group, then send `!enable-sigstack` in that group. The Getting started page walks through each step.'
							]
						},
						{
							q: 'Does everyone in the group need an account or a subscription?',
							a: [
								'No. One person subscribes and enables the group, and every member of that group can use every feature. Members don’t install anything or sign up.'
							]
						},
						{
							q: 'How much does it cost?',
							a: [
								`Monthly plans are ${PRICE_3_GROUPS} a month for up to three groups, or ${PRICE_10_GROUPS} a month for up to ten. Yearly plans are ${PRICE_3_GROUPS_YEARLY} and ${PRICE_10_GROUPS_YEARLY} a year, which works out to two months free.`,
								`For a limited time there is also a lifetime plan: pay once, ${PRICE_3_GROUPS_LIFETIME} or ${PRICE_10_GROUPS_LIFETIME}, with no renewals. See the Plans page for details.`
							]
						},
						{
							q: 'How do I turn features off or remove Sigstack?',
							a: [
								'Send `!translate-all-off`, `!translate-me-off` or `!transcribe-off` to turn a feature off, or `!leave` to leave a Language Thread. You can also remove Sigstack from the group like any other member.'
							]
						}
					]
				},
				{
					id: 'privacy',
					title: 'Privacy and TEEs',
					items: [
						{
							q: 'What is a TEE?',
							a: [
								'A Trusted Execution Environment (TEE) is a locked-off area inside a computer’s processor. Code running inside it works on data in memory that is encrypted by the chip itself.',
								'Everything outside that area, including the operating system and the company that owns the server, sees only encrypted data. Even someone with full control of the machine cannot read what the TEE is working on.'
							]
						},
						{
							q: 'How does a TEE keep my messages private?',
							a: [
								'Signal messages are end-to-end encrypted, and Sigstack is a member of your group, so it has to decrypt messages to translate them. It only does that inside the TEE.',
								'That means your messages are readable only in sealed memory, for as long as it takes to translate or transcribe them. The cloud host, people with access to the server, and anyone who breaks into the server see only encrypted data. The translation and transcription models run on sealed hardware too.'
							]
						},
						{
							q: 'Can the people who run Sigstack read my messages?',
							a: [
								'No. Message content is only decrypted inside the TEE, which we cannot look into. We can see technical metadata, such as when messages arrive, how large they are and which Signal accounts are involved, but not what they say.'
							]
						},
						{
							q: 'How can I check that for myself?',
							a: [
								'Send `!verify` followed by any text in a group with Sigstack. It replies with an attestation: a report signed by the processor that proves which code is running inside the TEE. Anyone can check that report against Sigstack’s published, open-source code.',
								'A privacy policy is a promise. An attestation is evidence you can check.'
							]
						},
						{
							q: 'Does Sigstack store my messages?',
							a: [
								'No. It reads a message, posts the translation or transcript, and doesn’t keep a copy. It does save your settings, such as which features are on and which Language Threads you joined, encrypted, so they survive a restart.'
							]
						},
						{
							q: 'What are the limits of this protection?',
							a: [
								'Everyone in the group sees Sigstack’s replies, just like any other message. A TEE protects data while it is processed. It does not hide metadata such as timing or message size, and it relies on the chip maker’s design being sound. `!verify` proves Sigstack’s own code; the translation service’s hardware is sealed, but its code is not covered by that check.',
								'The Privacy Policy has the full details.'
							]
						}
					]
				}
			]
		},
		getStarted: {
			title: 'Getting started',
			lead: 'Pay or redeem alpha, link your Signal account, invite Sigstack, then enable each group. Every member in an enabled group gets every feature.',
			eyebrow: 'Setup',
			steps: [
				{
					title: 'Subscribe or redeem alpha',
					body: 'On Plans, Subscribe for an all-access pack, or redeem an alpha code. You get a link code on the success / alpha page.'
				},
				{
					title: 'Link in Signal',
					body: 'Open a DM with Sigstack and send !link <code> (from your checkout success page or alpha redeem). Linking binds your Signal account—it is not the same as inviting the bot to a group.'
				},
				{
					title: 'Invite Sigstack',
					body: 'Create or open a Signal group and invite Sigstack (it auto-accepts). Inviting alone does not unlock any features until you link and enable.'
				},
				{
					title: 'Enable the group',
					body: 'In that group, send !enable-sigstack so everyone in the chat can use Language Threads, in-chat translation, and transcription. Then !help for the feature menus.'
				}
			],
			hubCommandsHeading: 'Hub commands',
			hubCommands: [
				{ command: '!help / !info', where: 'Any', effect: 'Sigstack hub menus' },
				{ command: '!privacy', where: 'Any', effect: 'Privacy, TEE, and !verify in one reply' },
				{ command: '!translation-threads', where: 'Any', effect: 'Language Threads menu' },
				{ command: '!translation-in-chat', where: 'Any', effect: 'In-chat translation menu' },
				{ command: '!transcription', where: 'Any', effect: 'Voice transcription menu' }
			]
		},
		plans: {
			title: 'Plans',
			lead: 'Start with an alpha code, or subscribe for all-access in your Signal groups. Every member in an enabled group gets Language Threads, In-chat Translation, and Transcription.',
			alphaBand: {
				eyebrow: 'Alpha',
				title: 'Try Sigstack free with an alpha code',
				lead: 'Full all-access for 90 days, with no checkout. Redeem your code, add Sigstack to a Signal group, then send `!enable-sigstack <code>` there.',
				ctaLabel: 'Redeem alpha code'
			},
			paid: {
				eyebrow: 'Subscribe',
				title: 'All-access packs',
				lead: 'One subscription unlocks every feature for all members in the groups you enable.',
				note: 'Language Threads and In-chat auto cannot run at the same time—choose one translation mode. Voice pairs with either.',
				offers: [
					{
						id: 'all-access-3',
						name: 'All-access · 3 groups',
						badge: 'Up to 3 groups',
						blurb:
							'Enable Sigstack in up to three Signal groups. Every member in those chats gets every feature.',
						priceLabel: PRICE_3_GROUPS,
						period: '/mo',
						ctaLabel: 'Subscribe'
					},
					{
						id: 'all-access-10',
						name: 'All-access · 10 groups',
						badge: 'Up to 10 groups',
						blurb:
							'Same all-access model for larger organizers—up to ten groups, all members included.',
						priceLabel: PRICE_10_GROUPS,
						period: '/mo',
						ctaLabel: 'Subscribe',
						featured: true
					}
				],
				yearlyOffers: [
					{
						id: 'all-access-3-yearly',
						name: 'All-access · 3 groups',
						badge: 'Up to 3 groups',
						blurb:
							'Enable Sigstack in up to three Signal groups. Every member in those chats gets every feature.',
						priceLabel: PRICE_3_GROUPS_YEARLY,
						period: '/yr',
						ctaLabel: 'Subscribe yearly'
					},
					{
						id: 'all-access-10-yearly',
						name: 'All-access · 10 groups',
						badge: 'Up to 10 groups',
						blurb:
							'Same all-access model for larger organizers—up to ten groups, all members included.',
						priceLabel: PRICE_10_GROUPS_YEARLY,
						period: '/yr',
						ctaLabel: 'Subscribe yearly',
						featured: true
					}
				],
				billing: {
					label: 'Billing',
					monthly: 'Monthly',
					yearly: 'Yearly',
					yearlyNote: '2 months free'
				},
				refundSummary:
					'Cancel any time and keep access until the end of the period you paid for. Payments are non-refundable, with a few exceptions.',
				refundLinkLabel: 'Refund Policy',
				ctaLoadingLabel: 'Starting checkout…',
				checkoutNotConfigured:
					'Checkout is not configured for this site build. Set PUBLIC_COMMERCE_API_BASE_URL and redeploy.',
				checkoutFailed: 'Could not start checkout. Try again in a moment.'
			},
			lifetime: {
				eyebrow: 'Limited offer',
				title: 'Lifetime access',
				lead: 'Pay once instead of every month. This is a limited offer: it is only available while it appears on this page, and we may end it at any time.',
				terms:
					'Final sale: not refundable, except in the cases in the Refund Policy. “Lifetime” means for as long as Sigstack operates, with the same group limit and fair use as the other plans.',
				offers: [
					{
						id: 'lifetime-3',
						name: 'Lifetime · 3 groups',
						badge: 'Up to 3 groups',
						blurb: 'Pay once and keep Sigstack in up to three Signal groups, with no renewals.',
						priceLabel: PRICE_3_GROUPS_LIFETIME,
						period: ' once',
						ctaLabel: 'Buy lifetime access'
					},
					{
						id: 'lifetime-10',
						name: 'Lifetime · 10 groups',
						badge: 'Up to 10 groups',
						blurb: 'Pay once and keep Sigstack in up to ten Signal groups, with no renewals.',
						priceLabel: PRICE_10_GROUPS_LIFETIME,
						period: ' once',
						ctaLabel: 'Buy lifetime access',
						featured: true
					}
				]
			},
			footnote:
				'Alpha is free with a code. Paid Subscribe opens Stripe Checkout; after payment, send !link in a Signal DM, invite Sigstack, then !enable-sigstack. Get started walks through the full path.'
		},
		checkoutSuccess: {
			title: 'You are subscribed',
			lead: 'Next, link Sigstack to your Signal account so your plan unlocks in chat.',
			eyebrow: 'Checkout',
			planPurchased: 'Plan purchased: {plan}.',
			planPurchasedGeneric: 'Your plan is ready.',
			linkHeading: 'Link in Signal',
			linkBody: 'Copy the command, open Sigstack, paste and send in a DM.',
			copyLabel: 'Copy command',
			copyDoneLabel: 'Copied',
			messageCta: 'Message Sigstack',
			signalLinkMissing: 'Signal link not configured yet—ask your organizer how to DM Sigstack.',
			signalSearchUsername: 'To open Sigstack in Signal, search for {username}.',
			missingCode:
				'We could not find a link code in this page URL. Check your Stripe receipt email for `!link <code>`, then send that command in a DM with Sigstack.',
			portalCta: 'Manage billing',
			portalComingSoon: 'Manage billing (coming soon)',
			getStartedCta: 'Full setup steps'
		},
		checkoutCancel: {
			title: 'Checkout canceled',
			lead: 'No charge was made and no entitlement was created. You can pick a plan whenever you are ready.',
			eyebrow: 'Checkout',
			plansCta: 'Back to Plans',
			getStartedCta: 'Full setup steps'
		},
		alpha: {
			title: 'Alpha',
			lead: 'Enter your code, add Sigstack to a Signal group, then turn it on with one command.',
			eyebrow: 'Alpha',
			codeLabel: 'Alpha code',
			codePlaceholder: 'Enter your code',
			submitLabel: 'Continue',
			errorEmpty: 'Enter an alpha code to continue.',
			errorTooLong: 'That code is too long. Check the code you were given and try again.',
			linkHeading: 'Turn on Sigstack in your group',
			linkBody:
				'Open Sigstack in Signal, tap its name, then Add to a group. In that group, paste and send this command.',
			copyLabel: 'Copy command',
			copyDoneLabel: 'Copied',
			messageCta: 'Open Sigstack in Signal',
			signalLinkMissing:
				'In Signal, find Sigstack by its username and add it to a group. Then paste and send this command in that group.',
			signalSearchUsername: 'To open Sigstack in Signal, search for {username}.',
			enableNext:
				'Everyone in that group can then use Sigstack. To turn it on in another group, add Sigstack there and send the same command.'
		}
	},
	ui: {
		trustLabel: 'What Sigstack does',
		trust: [
			{
				title: 'Private by hardware.',
				body: 'Runs in a trusted execution environment. Check it with `!verify`.'
			},
			{
				title: 'Translation your way.',
				body: 'Quote-replies in one chat, or a thread for each language.'
			},
			{
				title: 'Voice messages to text.',
				body: 'A transcript under each note, in the same group.'
			}
		],
		moreAbout: 'More about {feature}',
		video: {
			title: 'See how it works',
			lead: 'A two-minute tour of translation, Language Threads, transcription and the sealed hardware behind them.',
			languageNote: '',
			label: 'Explainer video: how Sigstack works',
			captionsLabel: 'English captions'
		},
		chatDemo: {
			caption:
				'Example Signal group chat: Sigstack replies to each message with a translation and posts a transcript under a voice message.',
			groupMeta: '24 members · Sigstack on',
			voiceMessage: 'Voice message',
			voiceQuote: 'voice message',
			transcriptLabel: 'Transcript:'
		},
		catalog: {
			calloutTitle: 'Different features, different language lists.',
			calloutBody:
				'Language Threads supports more languages than in-chat auto-translate. In-chat auto needs to detect the language of each message, so Basque and Swahili are available in Language Threads and manual `!translate` only.',
			showFor: 'Show languages for',
			count: '{count} languages',
			inSignal: 'In Signal:',
			listLabel: '{feature} languages',
			features: {
				threads: {
					label: 'Language Threads',
					hint: '`!translate-me-thread`, Bilingual Threads, `!list-langs`'
				},
				inChatAuto: {
					label: 'In-chat auto-translate',
					hint: '`!translate-all-on`, `!translate-me-on`, `!list-langs-in-chat`'
				},
				manual: {
					label: 'Manual translate (quote-reply)',
					hint: 'Reply with `!translate <code>`, same list as Language Threads'
				}
			}
		}
	},
	legalPrivacy: {
		title: 'Privacy Policy',
		updated: 'December 2026',
		sections: [
			{
				title: 'Who we are',
				body: [
					'Sigstack is a Signal bot for group translation and voice transcription, run by Bread Cooperative DAO LLC, a non-profit DAO LLC registered in the Republic of the Marshall Islands (reg. no. 10204-25) (“we”, “us”). This policy explains what information Sigstack and this website handle, why, and what choices you have.',
					'If you have a question about this policy or your information, email contact@bread.coop.'
				]
			},
			{
				title: 'How Sigstack is built to protect you',
				body: [
					'Sigstack runs inside a Trusted Execution Environment (TEE): sealed hardware where messages are decrypted and processed in encrypted memory that the company hosting the server cannot read. The translation and transcription service it uses also runs on sealed hardware. You can ask Sigstack to prove which code it is running by sending !verify in a group.',
					'Sigstack does not keep a history of your messages. It reads a message, does the job you turned on, posts the reply, and moves on.'
				]
			},
			{
				title: 'Information we process',
				body: 'Depending on the features a group turns on, Sigstack handles:',
				items: [
					'Message text in groups where translation is on, so it can be translated.',
					'Voice messages in groups where transcription is on, so they can be turned into text. Signal metadata is removed from the audio before it is transcribed.',
					'Signal identifiers (account IDs, phone numbers where Signal provides them, group IDs and display names) needed to read messages and post replies.',
					'Settings you choose, such as which features are on, your languages and which Language Threads you joined.',
					'Subscription records: your plan, its status and expiry, the groups you enabled, a one-time link code, and the customer and subscription IDs from our payment processor.'
				]
			},
			{
				title: 'Information we do not collect',
				items: [
					'A history of your messages, translations, transcripts or voice messages.',
					'Card or bank details. Payments are handled by our payment processor, which sends us only the IDs listed above.',
					'Advertising or tracking data. Sigstack and this website have no ads, analytics or tracking cookies.'
				]
			},
			{
				title: 'How we use information',
				items: [
					'To provide the features your group turned on: translation, Language Threads and transcription.',
					'To remember your settings and which groups your subscription covers.',
					'To manage subscriptions, billing status and support requests.',
					'To keep the service running and secure, for example by spotting abuse or failures.'
				]
			},
			{
				title: 'Who can see what',
				items: [
					'Members of a group see Sigstack’s replies, translations and transcripts, just like any other message in that group.',
					'The service that performs translation and transcription processes the text and audio sent to it, on sealed hardware, and only to return a result.',
					'Our hosting provider runs the server but cannot read inside the sealed hardware.',
					'People who operate Sigstack can see technical metadata, such as when messages arrive, their size and the Signal identifiers involved, but not message content.',
					'We do not sell your information or share it for advertising.'
				]
			},
			{
				title: 'How long we keep it',
				items: [
					'Messages and voice messages are processed in memory and not stored after the reply is sent.',
					'Settings are kept, encrypted, until you or your group turn the feature off or remove Sigstack, or until you ask us to delete them.',
					'Subscription records are kept while your subscription is active and afterwards as long as needed for billing, accounting and legal obligations.',
					'Technical logs are kept only as long as needed to run and secure the service.'
				]
			},
			{
				title: 'Your choices and rights',
				body: [
					'You can turn features off at any time from Signal, for example with !translate-me-off, !translate-all-off or !transcribe-off, and you can remove Sigstack from a group. You can leave a Language Thread with !leave.',
					'Depending on where you live, you may have the right to access, correct or delete your information, to object to or limit how we use it, and to complain to a data protection authority. To make a request, email contact@bread.coop. We may need to confirm you control the Signal account involved.'
				]
			},
			{
				title: 'This website',
				body: 'This website is static. It remembers your theme and language choice in your browser so the site looks the way you left it. Fonts are loaded from Google Fonts, which receives your IP address when the page loads. Checkout pages hand you to our payment processor, whose own privacy policy applies there.'
			},
			{
				title: 'Children',
				body: 'Sigstack is not intended for children under 13, or the minimum age for using Signal where you live, and we do not knowingly process their information.'
			},
			{
				title: 'Changes to this policy',
				body: 'We will update this page when how Sigstack handles information changes, and change the date at the top. If a change is significant, we will also announce it through Sigstack or this website.'
			},
			{
				title: 'Contact',
				body: 'Email contact@bread.coop with any privacy question or request.'
			}
		]
	},
	legalRefund: {
		title: 'Refund Policy',
		updated: 'December 2026',
		sections: [
			{
				title: 'Summary',
				body: 'Payments for Sigstack are non-refundable once complete, except in the cases listed below. You can cancel a monthly or yearly plan at any time.'
			},
			{
				title: 'Cancelling a monthly or yearly plan',
				items: [
					'Cancelling stops future renewals. You keep access until the end of the month or year you already paid for.',
					'We do not refund the unused part of a billing period.',
					'To cancel, email contact@bread.coop.'
				]
			},
			{
				title: 'The lifetime offer',
				items: [
					'Lifetime access is a limited offer. It is only available while it appears on the Plans page, and we may end it at any time.',
					'It is a final sale: it is not refundable, except in the cases listed below.',
					'“Lifetime” means for as long as Sigstack operates, with the same group limit and fair use as the other plans.'
				]
			},
			{
				title: 'When we do refund',
				items: [
					'You were charged twice, or charged by mistake.',
					'You were charged after you cancelled.',
					'Sigstack never worked in your group because of a problem on our side, and you tell us within 30 days of paying.',
					'The law that applies to you requires a refund.'
				]
			},
			{
				title: 'How to ask for a refund',
				body: [
					'Email contact@bread.coop with the date of the payment and the plan it was for. We reply within a few working days. Approved refunds go back to the original payment method; your bank decides how long that takes.',
					'If something went wrong, please contact us before disputing the charge with your bank, so we can fix it quickly.'
				]
			},
			{
				title: 'Changes',
				body: 'If we change this policy, we will update this page and the date at the top. Changes do not apply to payments made before them.'
			}
		]
	},
	legalTerms: {
		title: 'Terms of Service',
		updated: 'December 2026',
		sections: [
			{
				title: 'Who we are',
				body: 'Sigstack is operated by Bread Cooperative DAO LLC, a non-profit DAO LLC registered in the Republic of the Marshall Islands (reg. no. 10204-25). Contact: contact@bread.coop.'
			},
			{
				title: 'Service',
				body: 'Sigstack is provided as a Signal automation for translation and transcription. Availability depends on the operator’s deployment.'
			},
			{
				title: 'Acceptable use',
				body: 'Do not use the bot to harass, break Signal’s terms, or process unlawful content. Organizers are responsible for group membership and consent.'
			},
			{
				title: 'No warranty',
				body: 'Translations and transcripts may contain errors. The service is provided as-is without guarantees of accuracy or uptime.'
			},
			{
				title: 'Changes',
				body: 'We may update these terms when the service changes. The date at the top shows when they were last revised.'
			},
			{
				title: 'Payments, renewals and refunds',
				body: 'Monthly and yearly plans renew automatically until you cancel. The lifetime plan is a limited offer paid once; “lifetime” means for as long as Sigstack operates. Refunds are covered by the Refund Policy.'
			},
			{
				title: 'Contact',
				body: 'Email contact@bread.coop with questions about these terms.'
			}
		]
	}
};
