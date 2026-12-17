import type { SiteContent } from './types';

/** Monthly prices, shared by the Plans offers and the FAQ so they cannot drift. */
const PRICE_3_GROUPS = '$10';
const PRICE_10_GROUPS = '$25';
const PRICE_3_GROUPS_YEARLY = '$100';
const PRICE_10_GROUPS_YEARLY = '$250';
const PRICE_3_GROUPS_LIFETIME = '$299';
const PRICE_10_GROUPS_LIFETIME = '$749';

export const zh: SiteContent = {
	meta: {
		siteName: 'Sigstack',
		tagline: 'Signal 群组的私密翻译',
		description:
			'Sigstack 是一个用于 Signal 群聊的私密翻译机器人。它会自动翻译消息，为每种语言开设单独的子群，并把语音消息转成文字，这一切都在密封硬件中完成。'
	},
	pages: {
		home: {
			title: '你的 Signal 群组里说的不止一种语言吗？',
			lead: 'Sigstack 是一个用于 Signal 群组的私密翻译机器人。它实时翻译群聊，为每种语言开设单独的子群，并把语音消息转成文字，这一切都在云服务商无法读取的密封硬件中完成。',
			notChat:
				'Sigstack 不是聊天机器人。它在 Signal 里完成翻译和转写，让组织者不用离开 Signal 就能运营多语言群组。'
		},
		features: {
			title: '功能',
			lead: '选择适合你的 Signal 群组的方式。群内翻译让大家留在一个双语群里，用引用回复完成翻译；Language Threads 保留一个多语言主群，并为每种语言开一条单独的通道；语音转写把语音消息转成文字。Language Threads 和群内自动翻译不能同时运行，请选择其中一种翻译模式；语音转写可以与任一种搭配使用。',
			sections: [
				{
					id: 'in-chat',
					title: '群内翻译',
					blurb: '留在同一个双语群里。机器人会在同一个群中用另一种语言引用回复。',
					lead: '如果你的双语行动小组或互助群想留在同一个 Signal 群聊里，机器人会用另一种语言引用回复每条消息。只说一种语言的成员也能在群里跟上讨论：不需要另开子群，组织者也不用把每条消息发两遍。自动翻译支持 30 种可自动识别的语言（!list-langs-in-chat）；引用消息并发送 !translate，可以翻译成 Language Threads 支持的任何语言（!list-langs）。'
				},
				{
					id: 'language-threads',
					title: 'Language Threads',
					blurb: '一个多语言主群，加上每种语言各一个子群。多语言组织工作的最佳默认选择。',
					lead: '把一个多语言 Signal 群组作为你的行动小组或互助圈的主群，再为每种语言开一条单独的通道。组织者和双语成员在主群发言；更习惯西班牙语、英语、巴斯克语、斯瓦希里语或其他语言的人，可以加入对应的 Language Thread，用那种语言阅读和回复，谁都不用手动把消息发两遍。Language Threads 支持 32 种语言（!list-langs），比群内自动翻译更多。'
				},
				{
					id: 'transcription',
					title: '语音转写',
					blurb: '在群里把语音消息转成文字。可与任一种翻译模式搭配使用。',
					lead: '有人发送语音消息时，机器人可以发出一份文字稿，让不方便收听的人也能跟上进展。你可以开启自动转写，也可以引用某条语音消息单独转写一次；转写可以在使用翻译功能的同一批群组里使用。'
				}
			]
		},
		privacy: {
			title: '隐私与信任',
			lead: 'Sigstack 运行在可信执行环境（TEE）中：这是一种云服务商无法读取的密封硬件。隐私由芯片强制保障，而不只是靠一纸政策。',
			sections: [
				{
					id: 'what-is-a-tee',
					title: '什么是 TEE？',
					lead: 'TEE，即可信执行环境，是服务器处理器内部一块上锁的区域。其中的代码和消息在内存中由芯片本身加密，所以运营服务器的公司无法查看里面的内容。'
				},
				{
					id: 'how-sigstack',
					title: 'Sigstack 如何使用 TEE',
					lead: '一个 Signal 号码，运行在一个 TEE 中。文字和语音只在 TEE 内部解密。翻译和转写同样在密封硬件上运行，语音消息离开时只是去除了 Signal 元数据的音频。'
				},
				{
					id: 'promise-vs-proof',
					title: '承诺与证明',
					lead: '很多服务要求你相信一份隐私政策。我们使用硬件隔离，你可以在 Signal 里用 !verify 亲自检验。'
				},
				{
					id: 'limits',
					title: '局限',
					lead: '群成员仍能看到每一条消息，包括 Sigstack 的回复。运营者能看到元数据，例如时间、消息大小和电话号码，但看不到内容。翻译和转写服务需要处理消息文字和音频才能完成工作。!verify 证明的是 Sigstack 运行的代码，不涵盖翻译服务自身的代码。完整说明见隐私政策。'
				}
			]
		},
		faq: {
			title: '常见问题',
			lead: 'Sigstack 如何运作、费用多少，以及密封硬件如何保护你所在群组的消息隐私。',
			groups: [
				{
					id: 'basics',
					title: '基本介绍',
					items: [
						{
							q: 'Sigstack 是什么？',
							a: [
								'Sigstack 是一个可以加入 Signal 群组的机器人。它会翻译消息，让说不同语言的人能跟上同一场对话，还能把语音消息转成文字。',
								'它运行在密封硬件中，因此托管服务器的公司无法读取你的消息。'
							]
						},
						{
							q: 'Sigstack 是聊天机器人吗？',
							a: [
								'不是。你不能和它聊天。它只执行你的群组开启的功能：翻译消息、运行 Language Threads 和转写语音消息。`!help` 等命令可以显示它的菜单。'
							]
						},
						{
							q: '翻译是怎么实现的？',
							a: [
								'Sigstack 把每条消息发送给机器翻译和语音识别模型。这些模型同样运行在密封硬件上，语音消息在转写前会去除 Signal 元数据。',
								'机器翻译可能出错，尤其是遇到俚语、人名和非常短的消息时。重要的内容，请向发消息的人确认。'
							]
						},
						{
							q: '群内翻译和 Language Threads 有什么区别？',
							a: [
								'群内翻译让所有人留在同一个群里。Sigstack 会引用每条原始消息，并回复译文。发送 `!translate-all-on es en` 可为全群开启，发送 `!translate-me-on` 则只翻译你自己的消息。',
								'Language Threads 以你的主群为中心，为每种语言单独建一个子群。更习惯西班牙语的人可以发送 `!translate-me-thread es`，在那个子群里用西班牙语阅读所有内容，他们的回复会翻译后发回主群。',
								'一个群组只能使用其中一种，不能同时使用。语音转写与两者都可以搭配。'
							]
						},
						{
							q: '支持哪些语言？',
							a: [
								'Language Threads 支持 32 种语言，群内自动翻译支持 30 种。在 Signal 中发送 `!list-langs` 或 `!list-langs-in-chat` 可查看最新列表，也可以查看上方的「功能」部分。'
							]
						},
						{
							q: '语音转写是怎么工作的？',
							a: [
								'语音转写默认关闭，需要你手动开启。发送 `!transcribe-on` 可转写群里的每条语音消息，或者引用某一条语音消息并发送 `!transcribe`。文字稿会以回复的形式出现在语音消息下方。'
							]
						}
					]
				},
				{
					id: 'setup',
					title: '开始设置',
					items: [
						{
							q: '如何把 Sigstack 加入我的群组？',
							a: [
								'在「价格方案」页面订阅。在私聊中把 `!link` 和你的代码发给 Sigstack，邀请 Sigstack 加入你的 Signal 群组，然后在该群组中发送 `!enable-sigstack`。「快速上手」页面会逐步说明每一步。'
							]
						},
						{
							q: '群里每个人都需要注册账户或订阅吗？',
							a: [
								'不需要。只要一个人订阅并为群组启用，该群的所有成员都能使用全部功能。成员不需要安装任何东西，也不用注册。'
							]
						},
						{
							q: '费用是多少？',
							a: [
								`月付套餐为每月 ${PRICE_3_GROUPS}，最多可用于三个群组；或每月 ${PRICE_10_GROUPS}，最多可用于十个群组。年付套餐为每年 ${PRICE_3_GROUPS_YEARLY} 和 ${PRICE_10_GROUPS_YEARLY}，相当于免费送两个月。`,
								`限时期间还提供终身套餐：只需一次性支付 ${PRICE_3_GROUPS_LIFETIME} 或 ${PRICE_10_GROUPS_LIFETIME}，无需续费。详情请见「价格方案」页面。`
							]
						},
						{
							q: '如何关闭功能或移除 Sigstack？',
							a: [
								'发送 `!translate-all-off`、`!translate-me-off` 或 `!transcribe-off` 可关闭相应功能，发送 `!leave` 可退出某个 Language Thread。你也可以像移除其他成员一样，把 Sigstack 移出群组。'
							]
						}
					]
				},
				{
					id: 'privacy',
					title: '隐私与 TEE',
					items: [
						{
							q: '什么是 TEE？',
							a: [
								'可信执行环境（TEE）是计算机处理器内部一块被隔离开的区域。在其中运行的代码所处理的内存数据，由芯片本身加密。',
								'这块区域之外的一切，包括操作系统和拥有服务器的公司，都只能看到加密数据。即使有人完全控制了这台机器，也无法读取 TEE 正在处理的内容。'
							]
						},
						{
							q: 'TEE 如何保护我的消息隐私？',
							a: [
								'Signal 消息是端到端加密的，而 Sigstack 是你群组的一名成员，所以它必须解密消息才能翻译。它只在 TEE 内部进行解密。',
								'这意味着你的消息只在密封内存中可读，而且只持续翻译或转写所需的时间。云服务商、能访问服务器的人，以及任何入侵服务器的人，都只能看到加密数据。翻译和转写模型也运行在密封硬件上。'
							]
						},
						{
							q: '运营 Sigstack 的人能读到我的消息吗？',
							a: [
								'不能。消息内容只在 TEE 内部解密，而我们无法查看 TEE 内部。我们能看到技术元数据，例如消息何时到达、有多大以及涉及哪些 Signal 账户，但看不到消息内容。'
							]
						},
						{
							q: '我怎样自己验证这一点？',
							a: [
								'在有 Sigstack 的群里发送 `!verify`，后面加上任意文字。它会回复一份证明报告（attestation）：这是一份由处理器签名的报告，证明 TEE 内部正在运行哪些代码。任何人都可以拿这份报告与 Sigstack 公开发布的开源代码进行核对。',
								'隐私政策是一种承诺。证明报告是你可以亲自核查的证据。'
							]
						},
						{
							q: 'Sigstack 会保存我的消息吗？',
							a: [
								'不会。它读取消息，发出译文或文字稿，不保留副本。它会加密保存你的设置，例如开启了哪些功能、加入了哪些 Language Threads，以便重启后仍然有效。'
							]
						},
						{
							q: '这种保护有哪些局限？',
							a: [
								'群里的每个人都能看到 Sigstack 的回复，就像看到其他消息一样。TEE 保护的是处理过程中的数据。它不会隐藏时间或消息大小等元数据，而且它依赖于芯片制造商的设计本身可靠。`!verify` 证明的是 Sigstack 自己的代码；翻译服务的硬件是密封的，但它的代码不在这项检查的范围内。',
								'完整细节请见隐私政策。'
							]
						}
					]
				}
			]
		},
		getStarted: {
			title: '快速上手',
			lead: '付费订阅或兑换内测码，关联你的 Signal 账户，邀请 Sigstack，然后为每个群组启用。已启用群组中的每位成员都能使用全部功能。',
			eyebrow: '设置',
			steps: [
				{
					title: '订阅或兑换内测码',
					body: '在「价格方案」页面订阅全功能套餐，或兑换内测码。你会在支付成功页面或内测页面拿到一个关联码。'
				},
				{
					title: '在 Signal 中关联',
					body: '打开与 Sigstack 的私聊，发送 !link <code>（代码来自支付成功页面或内测码兑换页面）。关联会绑定你的 Signal 账户，这和邀请机器人进群不是一回事。'
				},
				{
					title: '邀请 Sigstack',
					body: '创建或打开一个 Signal 群组并邀请 Sigstack（它会自动接受邀请）。只邀请还不会解锁任何功能，需要先完成关联并启用。'
				},
				{
					title: '启用群组',
					body: '在该群组中发送 !enable-sigstack，让群里的每个人都能使用 Language Threads、群内翻译和语音转写。然后发送 !help 查看各功能菜单。'
				}
			],
			hubCommandsHeading: '总菜单命令',
			hubCommands: [
				{ command: '!help / !info', where: '任意位置', effect: 'Sigstack 总菜单' },
				{ command: '!privacy', where: '任意位置', effect: '在一条回复中说明隐私、TEE 和 !verify' },
				{ command: '!translation-threads', where: '任意位置', effect: 'Language Threads 菜单' },
				{ command: '!translation-in-chat', where: '任意位置', effect: '群内翻译菜单' },
				{ command: '!transcription', where: '任意位置', effect: '语音转写菜单' }
			]
		},
		plans: {
			title: '价格方案',
			lead: '先用内测码开始，或订阅全功能套餐，在你的 Signal 群组中使用。已启用群组中的每位成员都能使用 Language Threads、群内翻译和语音转写。',
			alphaBand: {
				eyebrow: '内测',
				title: '用内测码免费试用 Sigstack',
				lead: '90 天全功能使用，无需付款。兑换你的内测码，把 Sigstack 加入一个 Signal 群组，然后在群里发送 `!enable-sigstack <代码>`。',
				ctaLabel: '兑换内测码'
			},
			paid: {
				eyebrow: '订阅',
				title: '全功能套餐',
				lead: '一份订阅，即可为你启用的群组中的所有成员解锁全部功能。',
				note: 'Language Threads 和群内自动翻译不能同时运行，请选择一种翻译模式。语音转写可与任一种搭配使用。',
				offers: [
					{
						id: 'all-access-3',
						name: '全功能 · 3 个群组',
						badge: '最多 3 个群组',
						blurb: '在最多三个 Signal 群组中启用 Sigstack。这些群里的每位成员都能使用全部功能。',
						priceLabel: PRICE_3_GROUPS,
						period: '/月',
						ctaLabel: '订阅'
					},
					{
						id: 'all-access-10',
						name: '全功能 · 10 个群组',
						badge: '最多 10 个群组',
						blurb: '同样的全功能模式，适合规模更大的组织者：最多十个群组，包含所有成员。',
						priceLabel: PRICE_10_GROUPS,
						period: '/月',
						ctaLabel: '订阅',
						featured: true
					}
				],
				yearlyOffers: [
					{
						id: 'all-access-3-yearly',
						name: '全功能 · 3 个群组',
						badge: '最多 3 个群组',
						blurb: '在最多三个 Signal 群组中启用 Sigstack。这些群里的每位成员都能使用全部功能。',
						priceLabel: PRICE_3_GROUPS_YEARLY,
						period: '/年',
						ctaLabel: '按年订阅'
					},
					{
						id: 'all-access-10-yearly',
						name: '全功能 · 10 个群组',
						badge: '最多 10 个群组',
						blurb: '同样的全功能模式，适合规模更大的组织者：最多十个群组，包含所有成员。',
						priceLabel: PRICE_10_GROUPS_YEARLY,
						period: '/年',
						ctaLabel: '按年订阅',
						featured: true
					}
				],
				billing: {
					label: '计费周期',
					monthly: '月付',
					yearly: '年付',
					yearlyNote: '免费送 2 个月'
				},
				refundSummary: '可随时取消，并在已付费的周期结束前继续使用。付款不可退款，少数情况除外。',
				refundLinkLabel: '退款政策',
				ctaLoadingLabel: '正在前往结账…',
				checkoutNotConfigured:
					'此网站版本尚未配置结账功能。请设置 PUBLIC_COMMERCE_API_BASE_URL 并重新部署。',
				checkoutFailed: '无法开始结账，请稍后再试。'
			},
			lifetime: {
				eyebrow: '限时优惠',
				title: '终身使用权',
				lead: '只需支付一次，无需每月付费。这是一项限时优惠：仅在本页面展示期间提供，我们可能随时终止。',
				terms:
					'最终销售：不可退款，退款政策中列明的情况除外。「终身」指 Sigstack 持续运营的期间，群组数量上限和合理使用规则与其他套餐相同。',
				offers: [
					{
						id: 'lifetime-3',
						name: '终身 · 3 个群组',
						badge: '最多 3 个群组',
						blurb: '只需支付一次，即可在最多三个 Signal 群组中持续使用 Sigstack，无需续费。',
						priceLabel: PRICE_3_GROUPS_LIFETIME,
						period: ' 一次性',
						ctaLabel: '购买终身使用权'
					},
					{
						id: 'lifetime-10',
						name: '终身 · 10 个群组',
						badge: '最多 10 个群组',
						blurb: '只需支付一次，即可在最多十个 Signal 群组中持续使用 Sigstack，无需续费。',
						priceLabel: PRICE_10_GROUPS_LIFETIME,
						period: ' 一次性',
						ctaLabel: '购买终身使用权',
						featured: true
					}
				]
			},
			footnote:
				'内测凭内测码免费使用。付费订阅会打开 Stripe 结账页面；付款后，在 Signal 私聊中发送 !link，邀请 Sigstack，然后发送 !enable-sigstack。「快速上手」页面会完整介绍整个流程。'
		},
		checkoutSuccess: {
			title: '订阅成功',
			lead: '下一步，把 Sigstack 关联到你的 Signal 账户，在聊天中解锁你的套餐。',
			eyebrow: '结账',
			planPurchased: '已购买套餐：{plan}。',
			planPurchasedGeneric: '你的套餐已就绪。',
			linkHeading: '在 Signal 中关联',
			linkBody: '复制命令，打开 Sigstack，在私聊中粘贴并发送。',
			copyLabel: '复制命令',
			copyDoneLabel: '已复制',
			messageCta: '给 Sigstack 发消息',
			signalLinkMissing: 'Signal 链接尚未配置，请向你的组织者询问如何私聊 Sigstack。',
			signalSearchUsername: '要在 Signal 中打开 Sigstack，请搜索 {username}。',
			missingCode:
				'在此页面的网址中找不到关联码。请在 Stripe 收据邮件中查找 `!link <code>`，然后在与 Sigstack 的私聊中发送该命令。',
			portalCta: '管理账单',
			portalComingSoon: '管理账单（即将推出）',
			getStartedCta: '完整设置步骤'
		},
		checkoutCancel: {
			title: '已取消结账',
			lead: '未产生任何扣款，也没有开通任何使用权限。你准备好后随时可以选择套餐。',
			eyebrow: '结账',
			plansCta: '返回价格方案',
			getStartedCta: '完整设置步骤'
		},
		alpha: {
			title: '内测',
			lead: '输入你的代码，把 Sigstack 加入一个 Signal 群组，然后用一条命令开启。',
			eyebrow: '内测',
			codeLabel: '内测码',
			codePlaceholder: '输入你的代码',
			submitLabel: '继续',
			errorEmpty: '请输入内测码以继续。',
			errorTooLong: '这个代码太长了。请核对你收到的代码后重试。',
			linkHeading: '在你的群组中开启 Sigstack',
			linkBody:
				'在 Signal 中打开 Sigstack，点按它的名字，然后选择“添加到群组”。在该群组中粘贴并发送这条命令。',
			copyLabel: '复制命令',
			copyDoneLabel: '已复制',
			messageCta: '在 Signal 中打开 Sigstack',
			signalLinkMissing:
				'在 Signal 中通过用户名找到 Sigstack 并把它加入群组，然后在该群组中粘贴并发送这条命令。',
			signalSearchUsername: '要在 Signal 中打开 Sigstack，请搜索 {username}。',
			enableNext:
				'之后群里的每个人都能使用 Sigstack。要在其他群组开启，把 Sigstack 加入那个群组并发送同一条命令。'
		}
	},
	ui: {
		trustLabel: 'Sigstack 能做什么',
		trust: [
			{
				title: '硬件保障隐私。',
				body: '运行在可信执行环境中。可以用 `!verify` 亲自验证。'
			},
			{
				title: '按你的方式翻译。',
				body: '在一个群聊里引用回复，或为每种语言各开一个子群。'
			},
			{
				title: '语音消息转文字。',
				body: '每条语音消息下方都有文字稿，就在同一个群里。'
			}
		],
		moreAbout: '进一步了解「{feature}」',
		video: {
			title: '看看它如何运作',
			lead: '两分钟了解翻译、Language Threads、语音转写，以及背后的密封硬件。',
			languageNote: '视频为英文，配有英文字幕。',
			label: '介绍视频：Sigstack 如何运作',
			captionsLabel: '英文字幕'
		},
		chatDemo: {
			caption: '示例 Signal 群聊：Sigstack 用译文回复每条消息，并在一条语音消息下方发出文字稿。',
			groupMeta: '24 位成员 · Sigstack 已开启',
			voiceMessage: '语音消息',
			voiceQuote: '语音消息',
			transcriptLabel: '文字稿：'
		},
		catalog: {
			calloutTitle: '功能不同，支持的语言也不同。',
			calloutBody:
				'Language Threads 支持的语言比群内自动翻译更多。群内自动翻译需要识别每条消息的语言，所以巴斯克语和斯瓦希里语只能在 Language Threads 和手动 `!translate` 中使用。',
			showFor: '查看以下功能支持的语言',
			count: '{count} 种语言',
			inSignal: '在 Signal 中：',
			listLabel: '「{feature}」支持的语言',
			features: {
				threads: {
					label: 'Language Threads',
					hint: '`!translate-me-thread`、Bilingual Threads、`!list-langs`'
				},
				inChatAuto: {
					label: '群内自动翻译',
					hint: '`!translate-all-on`、`!translate-me-on`、`!list-langs-in-chat`'
				},
				manual: {
					label: '手动翻译（引用回复）',
					hint: '用 `!translate <code>` 回复，语言列表与 Language Threads 相同'
				}
			}
		}
	},
	legalPrivacy: {
		title: '隐私政策',
		updated: '2026 年 12 月',
		sections: [
			{
				title: '我们是谁',
				body: [
					'Sigstack 是一个用于群组翻译和语音转写的 Signal 机器人，由 Bread Cooperative DAO LLC（一家在马绍尔群岛共和国注册的非营利 DAO LLC，注册号 10204-25）（以下称「我们」）运营。本政策说明 Sigstack 和本网站会处理哪些信息、为什么处理，以及你有哪些选择。',
					'如果你对本政策或你的信息有任何疑问，请发送邮件至 contact@bread.coop。'
				]
			},
			{
				title: 'Sigstack 如何从设计上保护你',
				body: [
					'Sigstack 运行在可信执行环境（TEE）中：这是一种密封硬件，消息在其中解密，并在托管服务器的公司无法读取的加密内存中处理。它所使用的翻译和转写服务也运行在密封硬件上。你可以在群里发送 !verify，让 Sigstack 证明它正在运行哪些代码。',
					'Sigstack 不保留你的消息记录。它读取一条消息，完成你开启的任务，发出回复，然后就继续处理下一条。'
				]
			},
			{
				title: '我们处理的信息',
				body: '根据群组开启的功能，Sigstack 会处理：',
				items: [
					'已开启翻译的群组中的消息文字，以便进行翻译。',
					'已开启转写的群组中的语音消息，以便转成文字。音频在转写前会去除 Signal 元数据。',
					'读取消息和发出回复所需的 Signal 标识信息（账户 ID、Signal 提供时的电话号码、群组 ID 和显示名称）。',
					'你选择的设置，例如开启了哪些功能、你的语言，以及你加入了哪些 Language Threads。',
					'订阅记录：你的套餐、其状态和到期时间、你启用的群组、一次性关联码，以及来自我们支付处理商的客户 ID 和订阅 ID。'
				]
			},
			{
				title: '我们不收集的信息',
				items: [
					'你的消息、译文、文字稿或语音消息的历史记录。',
					'银行卡或银行账户信息。付款由我们的支付处理商处理，它只会向我们发送上文列出的 ID。',
					'广告或追踪数据。Sigstack 和本网站没有广告、数据分析或追踪 Cookie。'
				]
			},
			{
				title: '我们如何使用信息',
				items: [
					'提供你的群组所开启的功能：翻译、Language Threads 和语音转写。',
					'记住你的设置，以及你的订阅涵盖哪些群组。',
					'管理订阅、账单状态和支持请求。',
					'维持服务的运行和安全，例如发现滥用行为或故障。'
				]
			},
			{
				title: '谁能看到什么',
				items: [
					'群组成员能看到 Sigstack 的回复、译文和文字稿，就像该群中的其他消息一样。',
					'执行翻译和转写的服务会在密封硬件上处理发送给它的文字和音频，且仅用于返回结果。',
					'我们的托管服务商运行服务器，但无法读取密封硬件内部的内容。',
					'运营 Sigstack 的人员能看到技术元数据，例如消息何时到达、消息大小和涉及的 Signal 标识信息，但看不到消息内容。',
					'我们不会出售你的信息，也不会为广告目的分享你的信息。'
				]
			},
			{
				title: '我们保留多久',
				items: [
					'消息和语音消息在内存中处理，发出回复后不会存储。',
					'设置会加密保存，直到你或你的群组关闭该功能或移除 Sigstack，或你要求我们删除为止。',
					'订阅记录在你的订阅有效期间保留，订阅结束后，按账单、会计和法律义务所需的时长继续保留。',
					'技术日志仅在运行和保障服务安全所需的时间内保留。'
				]
			},
			{
				title: '你的选择和权利',
				body: [
					'你可以随时在 Signal 中关闭功能，例如使用 !translate-me-off、!translate-all-off 或 !transcribe-off，也可以把 Sigstack 移出群组。你可以用 !leave 退出某个 Language Thread。',
					'根据你所在的地区，你可能有权访问、更正或删除你的信息，反对或限制我们使用这些信息，以及向数据保护机构投诉。如需提出请求，请发送邮件至 contact@bread.coop。我们可能需要确认你控制着相关的 Signal 账户。'
				]
			},
			{
				title: '本网站',
				body: '本网站是静态网站。它会在你的浏览器中记住你选择的主题和语言，让网站保持你上次离开时的样子。字体从 Google Fonts 加载，页面加载时 Google Fonts 会收到你的 IP 地址。结账页面会把你转到我们的支付处理商，在那里适用其自己的隐私政策。'
			},
			{
				title: '儿童',
				body: 'Sigstack 不面向 13 岁以下的儿童，或未达到你所在地区使用 Signal 最低年龄的人，我们也不会在知情的情况下处理他们的信息。'
			},
			{
				title: '本政策的变更',
				body: '当 Sigstack 处理信息的方式发生变化时，我们会更新本页面，并修改页面顶部的日期。如果变更较为重大，我们还会通过 Sigstack 或本网站发布通知。'
			},
			{
				title: '联系我们',
				body: '如有任何隐私问题或请求，请发送邮件至 contact@bread.coop。'
			}
		]
	},
	legalRefund: {
		title: '退款政策',
		updated: '2026 年 12 月',
		sections: [
			{
				title: '概要',
				body: 'Sigstack 的付款一经完成即不可退款，下文列出的情况除外。你可以随时取消月付或年付套餐。'
			},
			{
				title: '取消月付或年付套餐',
				items: [
					'取消后将停止后续续费。你可以继续使用，直到你已付费的当月或当年结束。',
					'我们不对计费周期中未使用的部分退款。',
					'如需取消，请发送邮件至 contact@bread.coop。'
				]
			},
			{
				title: '终身优惠',
				items: [
					'终身使用权是一项限时优惠。它仅在「价格方案」页面展示期间提供，我们可能随时终止。',
					'它属于最终销售：不可退款，下文列出的情况除外。',
					'「终身」指 Sigstack 持续运营的期间，群组数量上限和合理使用规则与其他套餐相同。'
				]
			},
			{
				title: '我们会退款的情况',
				items: [
					'你被重复扣款，或被误扣款。',
					'你在取消后仍被扣款。',
					'因我们这边的问题，Sigstack 从未在你的群组中正常运行，且你在付款后 30 天内告知我们。',
					'适用于你的法律要求退款。'
				]
			},
			{
				title: '如何申请退款',
				body: [
					'请发送邮件至 contact@bread.coop，注明付款日期和对应的套餐。我们会在几个工作日内回复。获批的退款将退回原支付方式；到账需要多长时间由你的银行决定。',
					'如果出了问题，请在向银行对该笔扣款提出争议之前先联系我们，以便我们尽快解决。'
				]
			},
			{
				title: '变更',
				body: '如果我们修改本政策，会更新本页面及页面顶部的日期。变更不适用于变更之前已完成的付款。'
			}
		]
	},
	legalTerms: {
		title: '服务条款',
		updated: '2026 年 12 月',
		sections: [
			{
				title: '我们是谁',
				body: 'Sigstack 由 Bread Cooperative DAO LLC（一家在马绍尔群岛共和国注册的非营利 DAO LLC，注册号 10204-25）运营。联系邮箱：contact@bread.coop。'
			},
			{
				title: '服务',
				body: 'Sigstack 是一项用于翻译和转写的 Signal 自动化服务。其可用性取决于运营者的部署情况。'
			},
			{
				title: '可接受的使用',
				body: '请勿使用本机器人骚扰他人、违反 Signal 的条款或处理违法内容。组织者对群组成员及成员的同意负责。'
			},
			{
				title: '不提供保证',
				body: '译文和文字稿可能有错误。本服务按「现状」提供，不保证准确性或正常运行时间。'
			},
			{
				title: '变更',
				body: '服务发生变化时，我们可能会更新本条款。顶部的日期为本条款最近一次修订的时间。'
			},
			{
				title: '付款、续费和退款',
				body: '月付和年付套餐会自动续费，直到你取消为止。终身套餐是一次性付款的限时优惠；「终身」指 Sigstack 持续运营的期间。退款事宜适用退款政策。'
			},
			{
				title: '联系我们',
				body: '如对本条款有疑问，请发送邮件至 contact@bread.coop。'
			}
		]
	}
};
