import type { DiagramText } from './types';

export const diagramsJa: DiagramText = {
	languageThreads: {
		srDescription:
			'Language Threads のアニメーション。まず、多言語のメイングループのメッセージが、言語ごとのサイドグループに配信されます。次に、スペイン語のサイドグループでの返信がメインに転送され、ほかのサイドグループには翻訳されて届きます。',
		mainGroupLabel: 'メイン · 多言語',
		mainRelayTag: 'スレッドから転送',
		spanishThreadLabel: 'スペイン語 · Stacked',
		englishThreadLabel: '英語 · Stacked',
		frenchThreadLabel: 'フランス語 · Stacked',
		relayTag: '転送',
		replyTag: '返信',
		translateTag: '翻訳',
		organizerName: 'オーガナイザー',
		replierName: 'Ana',
		replierInMainLabel: 'Ana · スペイン語',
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
		legendRelay: '同じ言語 → 転送',
		legendTranslate: 'ほかの言語 → 翻訳',
		legendLoop: '繰り返し：メインが投稿し、スペイン語のスレッドが返信',
		ruleMainToSidecarsLabel: 'メイン → サイド：',
		ruleMainToSidecarsText: '同じ言語には転送、それ以外には翻訳',
		ruleSidecarToMainLabel: 'サイド → メイン：',
		ruleSidecarToMainText: '転送のみ（メインは多言語のまま）',
		ruleSidecarToSidecarsLabel: 'サイド → ほかのサイド：',
		ruleSidecarToSidecarsText: '翻訳'
	},
	inChat: {
		srDescription:
			'チャット内翻訳：1つのバイリンガルな Signal グループ。日本語のメッセージはそのまま残り、ボットが英語の翻訳を引用返信します。',
		groupLabel: 'キャンペーン · 2言語',
		sameGroupTag: '同じグループ',
		organizerName: 'オーガナイザー',
		originalMessage: '3時に広場で集合です',
		botReplyLabel: 'Sigstack · 引用返信',
		translatedMessage: '🇺🇸 Meeting at the plaza at 3',
		replyHint: '原文はそのまま · 翻訳は下に',
		ruleSameGroupLabel: '同じグループ：',
		ruleSameGroupText: '翻訳は引用返信で届き、原文はそのまま残ります',
		rulePairLabel: '2言語：',
		rulePairText: 'グループ全体または自分だけで、2つの言語を自動翻訳',
		ruleManualLabel: '手動：',
		ruleManualBefore: '引用して ',
		ruleManualAfter: ' でいつでも翻訳'
	},
	transcription: {
		srDescription:
			'音声の文字起こし：Signal グループのボイスメモが、ボットによる引用返信の文字起こしになります。',
		groupLabel: '相互扶助 · 音声オン',
		speechToTextTag: '音声 → テキスト',
		memberName: 'メンバー',
		voiceNoteLabel: '🎙 ボイスメモ · 0:18',
		botReplyLabel: 'Sigstack · 引用返信',
		transcriptMessage: '📝 文字起こし：物資は B 扉へ',
		ruleOptInLabel: 'オプトイン：',
		ruleOptInBefore: '有効にするまで自動はオフ。または引用して ',
		ruleOptInAfter: '',
		rulePrivacySttLabel: 'プライバシーに配慮した音声認識：',
		rulePrivacySttText: '文字起こしの前に、音声から Signal のメタデータを除去',
		ruleComposesLabel: '組み合わせ：',
		ruleComposesText:
			'文字起こしは通常の投稿と同じように、チャット内翻訳や Language Threads にも流れます'
	},
	privacyTrust: {
		srDescription:
			'Signal グループのメッセージは、Sigstack の封印された TEE に入り、次に封印された翻訳・文字起こしサービスを通り、返信がグループに戻ります。',
		title: '処理の流れ',
		plaintextTag: '平文は封印された箱の中だけ',
		signalGroupLabel: 'Signal グループ',
		signalChatLine: 'E2E チャット',
		signalVoiceLine: '+ ボイスメモ',
		sealedTeeLabel: '封印された TEE',
		teeAppLine: 'Sigstack',
		teeDecryptLine: 'ここで復号',
		sealedServiceLabel: '封印されたサービス',
		serviceTranslateLine: '翻訳',
		serviceTranscribeLine: '+ 文字起こし',
		ruleDecryptLabel: 'TEE で復号：',
		ruleDecryptText: 'Signal の平文は、封印されたボットの中にしか存在しません',
		ruleStripMetadataLabel: 'メタデータを除去：',
		ruleStripMetadataText: '外に送る音声には、電話番号、グループ ID、ファイル名が含まれません',
		ruleReturnLabel: 'Signal に戻す：',
		ruleReturnText: '翻訳と文字起こしは、グループ内に投稿されます'
	},
	privacyTee: {
		srDescription:
			'クラウド事業者の中に、封印された TEE があります。Sigstack が動作する封印された領域の中のメモリを、事業者は読むことができません。',
		cloudHostLabel: 'クラウド事業者',
		cloudHostTag: 'マシンを貸す · 中は読めない',
		teeLabel: '信頼できる実行環境',
		encryptedMemoryLine: '暗号化されたメモリ · チップが封印',
		runsHereLine: 'Sigstack はここで動作',
		hostBlockedHint: '事業者は平文を読めない',
		ruleIsolationLabel: '隔離：',
		ruleIsolationText: 'ホストもハイパーバイザーも TEE のメモリを読めません',
		ruleAttestationLabel: 'アテステーション：',
		ruleAttestationText: '中に封印されたソフトウェアを、外部から検証できます'
	},
	privacyPromise: {
		srDescription:
			'ポリシーによる約束と、チャット内で検証できるハードウェアに裏付けられた証明の比較。',
		title: '信頼のモデル',
		policyVsHardwareTag: 'ポリシー vs ハードウェア',
		typicalBotLabel: '一般的なクラウドのボット',
		privacyPolicyLine: 'プライバシーポリシー',
		legalAgreementLine: '法的な合意',
		trustVendorHint: '提供元を信じるしかない',
		sigstackLabel: 'Sigstack',
		teeIsolationLine: 'TEE による隔離',
		verifyChallengeLine: '!verify で確認',
		checkBoxHint: '中身を自分で確かめられる',
		rulePromiseLabel: '約束：',
		rulePromiseText: '書面の約束は、実際には事業者が破ることもできます',
		ruleProofLabel: '証明：',
		ruleProofBefore: '封印されたメモリと ',
		ruleProofAfter: ' で、Sigstack が実行するコードを確認'
	}
};
