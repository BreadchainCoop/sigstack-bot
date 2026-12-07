import type { DiagramText } from './types';

export const diagramsZh: DiagramText = {
	languageThreads: {
		srDescription:
			'Language Threads 动画。首先，多语言主群中的一条消息分发到各个语言子群。然后，西班牙语子群中的一条回复转发回主群，并翻译到其他子群。',
		mainGroupLabel: '主群 · 多语言',
		mainRelayTag: '来自子群的转发',
		spanishThreadLabel: '西班牙语 · Stacked',
		englishThreadLabel: '英语 · Stacked',
		frenchThreadLabel: '法语 · Stacked',
		relayTag: '转发',
		replyTag: '回复',
		translateTag: '翻译',
		organizerName: '组织者',
		replierName: 'Ana',
		replierInMainLabel: 'Ana · 西班牙语',
		// Main is multilingual; the Spanish thread relays this message unchanged.
		organizerMessageMain: 'Hola equipo, meeting at 3',
		// Shown in the English thread: stays in English.
		organizerMessageEnglish: 'Hi team, meeting at 3',
		// Shown in the French thread: stays in French.
		organizerMessageFrench: "Salut l'equipe, reunion 15h",
		// Ana's reply in the Spanish thread (also relayed into main): stays in Spanish.
		replyMessageSpanish: '¿A qué hora exactamente?',
		// Shown in the English thread: stays in English.
		replyMessageEnglish: 'What time exactly?',
		// Shown in the French thread: stays in French.
		replyMessageFrench: 'A quelle heure exactement?',
		legendRelay: '同一语言 → 转发',
		legendTranslate: '其他语言 → 翻译',
		legendLoop: '循环：主群发言，然后西班牙语子群回复',
		ruleMainToSidecarsLabel: '主群 → 子群：',
		ruleMainToSidecarsText: '同语言直接转发，其余翻译',
		ruleSidecarToMainLabel: '子群 → 主群：',
		ruleSidecarToMainText: '仅转发（主群保持多语言）',
		ruleSidecarToSidecarsLabel: '子群 → 其他子群：',
		ruleSidecarToSidecarsText: '翻译'
	},
	inChat: {
		srDescription:
			'群内翻译：一个双语 Signal 群组。一条中文消息保留在原处；机器人用英文译文引用回复。',
		groupLabel: '行动小组 · 双语',
		sameGroupTag: '同一个群',
		organizerName: '组织者',
		originalMessage: '3 点在广场开会',
		botReplyLabel: 'Sigstack · 引用回复',
		translatedMessage: '🇺🇸 Meeting at the plaza at 3',
		replyHint: '原文保留 · 译文在下',
		ruleSameGroupLabel: '同一个群：',
		ruleSameGroupText: '译文以引用回复发出，原文保留',
		rulePairLabel: '语言对：',
		rulePairText: '为两种语言开启全群或个人自动翻译',
		ruleManualLabel: '手动：',
		ruleManualBefore: '随时引用消息并发送 ',
		ruleManualAfter: ''
	},
	transcription: {
		srDescription: '语音转写：Signal 群组中的一条语音消息，变成机器人引用回复的文字稿。',
		groupLabel: '互助群 · 语音已开启',
		speechToTextTag: '语音 → 文字',
		memberName: '成员',
		voiceNoteLabel: '🎙 语音消息 · 0:18',
		botReplyLabel: 'Sigstack · 引用回复',
		transcriptMessage: '📝 文字稿：物资在 B 门',
		ruleOptInLabel: '需要开启：',
		ruleOptInBefore: '自动转写默认关闭；也可引用消息并发送 ',
		ruleOptInAfter: '',
		rulePrivacySttLabel: '注重隐私的语音识别：',
		rulePrivacySttText: '音频在转写前去除 Signal 元数据',
		ruleComposesLabel: '可搭配：',
		ruleComposesText: '文字稿像普通消息一样，可进入群内翻译或 Language Threads'
	},
	privacyTrust: {
		srDescription:
			'Signal 群组消息进入 Sigstack 的密封 TEE，再进入密封的翻译和转写服务，回复随后返回群组。',
		title: '处理路径',
		plaintextTag: '明文只存在于密封区域内',
		signalGroupLabel: 'Signal 群组',
		signalChatLine: '端到端加密聊天',
		signalVoiceLine: '+ 语音消息',
		sealedTeeLabel: '密封 TEE',
		teeAppLine: 'Sigstack',
		teeDecryptLine: '在此解密',
		sealedServiceLabel: '密封服务',
		serviceTranslateLine: '翻译',
		serviceTranscribeLine: '+ 转写',
		ruleDecryptLabel: '在 TEE 中解密：',
		ruleDecryptText: 'Signal 明文只存在于密封的机器人内部',
		ruleStripMetadataLabel: '去除元数据：',
		ruleStripMetadataText: '发出的语音不含电话号码、群组 ID 或文件名',
		ruleReturnLabel: '返回 Signal：',
		ruleReturnText: '译文和文字稿发回群内'
	},
	privacyTee: {
		srDescription: '云服务商包围着一个密封的 TEE。云服务商无法读取 Sigstack 所在密封区域内的内存。',
		cloudHostLabel: '云服务商',
		cloudHostTag: '租用机器 · 无法读取内部',
		teeLabel: '可信执行环境',
		encryptedMemoryLine: '加密内存 · 由芯片密封',
		runsHereLine: 'Sigstack 在此运行',
		hostBlockedHint: '云服务商无法读取明文',
		ruleIsolationLabel: '隔离：',
		ruleIsolationText: '云服务商和虚拟机管理程序无法读取 TEE 内存',
		ruleAttestationLabel: '远程证明：',
		ruleAttestationText: '远程各方可以验证密封在内部的是什么软件'
	},
	privacyPromise: {
		srDescription: '对比：政策上的承诺，与由硬件支撑、可在聊天中验证的证明。',
		title: '信任模型',
		policyVsHardwareTag: '政策与硬件',
		typicalBotLabel: '典型云端机器人',
		privacyPolicyLine: '隐私政策',
		legalAgreementLine: '法律协议',
		trustVendorHint: '你得信任服务商',
		sigstackLabel: 'Sigstack',
		teeIsolationLine: 'TEE 隔离',
		verifyChallengeLine: '!verify 验证',
		checkBoxHint: '你可以亲自查验',
		rulePromiseLabel: '承诺：',
		rulePromiseText: '书面条款，托管方在实际中仍可能违反',
		ruleProofLabel: '证明：',
		ruleProofBefore: '密封内存，加上 ',
		ruleProofAfter: '，用于验证 Sigstack 运行的代码'
	}
};
