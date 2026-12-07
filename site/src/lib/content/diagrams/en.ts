import type { DiagramText } from './types';

export const diagramsEn: DiagramText = {
	languageThreads: {
		srDescription:
			'Language Threads animation. First a message from the multilingual main fans out to language sidecars. Then a Spanish sidecar reply relays into main and translates into the other sidecars.',
		mainGroupLabel: 'Main · multilingual',
		mainRelayTag: 'relay from thread',
		spanishThreadLabel: 'Spanish · Stacked',
		englishThreadLabel: 'English · Stacked',
		frenchThreadLabel: 'French · Stacked',
		relayTag: 'relay',
		replyTag: 'reply',
		translateTag: 'translate',
		organizerName: 'Organizer',
		replierName: 'Ana',
		replierInMainLabel: 'Ana · Spanish',
		// Main is multilingual; the Spanish thread relays this message unchanged.
		organizerMessageMain: 'Hola equipo — meeting at 3',
		// Shown in the English thread: stays in English.
		organizerMessageEnglish: 'Hi team — meeting at 3',
		// Shown in the French thread: stays in French.
		organizerMessageFrench: "Salut l'equipe — reunion 15h",
		// Ana's reply in the Spanish thread (also relayed into main): stays in Spanish.
		replyMessageSpanish: '¿A qué hora exactamente?',
		// Shown in the English thread: stays in English.
		replyMessageEnglish: 'What time exactly?',
		// Shown in the French thread: stays in French.
		replyMessageFrench: 'A quelle heure exactement?',
		legendRelay: 'same language → relay',
		legendTranslate: 'other language → translate',
		legendLoop: 'Loop: main posts, then a Spanish thread replies',
		ruleMainToSidecarsLabel: 'Main → sidecars:',
		ruleMainToSidecarsText: 'relay matching language, translate the rest',
		ruleSidecarToMainLabel: 'Sidecar → main:',
		ruleSidecarToMainText: 'relay only (main stays multilingual)',
		ruleSidecarToSidecarsLabel: 'Sidecar → other sidecars:',
		ruleSidecarToSidecarsText: 'translate'
	},
	inChat: {
		srDescription:
			'In-chat translation: one bilingual Signal group. An English message stays in place; the bot quote-replies with a Spanish translation.',
		groupLabel: 'Campaign · bilingual',
		sameGroupTag: 'same group',
		organizerName: 'Organizer',
		originalMessage: 'Meeting at the plaza at 3',
		botReplyLabel: 'Sigstack · quote-reply',
		translatedMessage: '🇪🇸 Reunión en la plaza a las 3',
		replyHint: 'original stays · translation below',
		ruleSameGroupLabel: 'Same group:',
		ruleSameGroupText: 'translation is a quote-reply; the original stays',
		rulePairLabel: 'Pair:',
		rulePairText: 'group-wide or personal auto for two languages',
		ruleManualLabel: 'Manual:',
		ruleManualBefore: 'quote ',
		ruleManualAfter: ' anytime'
	},
	transcription: {
		srDescription:
			'Voice transcription: a voice note in a Signal group becomes a quote-reply transcript from the bot.',
		groupLabel: 'Mutual aid · voice on',
		speechToTextTag: 'speech → text',
		memberName: 'Member',
		voiceNoteLabel: '🎙 Voice note · 0:18',
		botReplyLabel: 'Sigstack · quote-reply',
		transcriptMessage: '📝 Transcript: Supplies at door B',
		ruleOptInLabel: 'Opt-in:',
		ruleOptInBefore: 'auto off until enabled; or quote ',
		ruleOptInAfter: '',
		rulePrivacySttLabel: 'Privacy-shaped STT:',
		rulePrivacySttText: 'audio stripped of Signal metadata before transcription',
		ruleComposesLabel: 'Composes:',
		ruleComposesText: 'transcript can fan into In-chat or Language Threads like a normal post'
	},
	privacyTrust: {
		srDescription:
			"Signal group messages enter Sigstack's sealed TEE, then a sealed translation and transcription service, and replies return to the group.",
		title: 'Processing path',
		plaintextTag: 'plaintext only inside sealed boxes',
		signalGroupLabel: 'Signal group',
		signalChatLine: 'E2E chat',
		signalVoiceLine: '+ voice notes',
		sealedTeeLabel: 'Sealed TEE',
		teeAppLine: 'Sigstack',
		teeDecryptLine: 'decrypts here',
		sealedServiceLabel: 'Sealed service',
		serviceTranslateLine: 'Translate',
		serviceTranscribeLine: '+ transcribe',
		ruleDecryptLabel: 'Decrypt in TEE:',
		ruleDecryptText: 'Signal plaintext exists only inside the sealed bot',
		ruleStripMetadataLabel: 'Strip metadata:',
		ruleStripMetadataText: 'outbound voice has no phone, group id, or filename',
		ruleReturnLabel: 'Return to Signal:',
		ruleReturnText: 'translations and transcripts post back in-group'
	},
	privacyTee: {
		srDescription:
			'A cloud host surrounds a sealed TEE. The host cannot read memory inside the sealed region where Sigstack runs.',
		cloudHostLabel: 'Cloud host',
		cloudHostTag: 'rents the machine · cannot read inside',
		teeLabel: 'Trusted Execution Environment',
		encryptedMemoryLine: 'Encrypted memory · sealed by the chip',
		runsHereLine: 'Sigstack runs here',
		hostBlockedHint: 'host blocked from reading plaintext',
		ruleIsolationLabel: 'Isolation:',
		ruleIsolationText: 'host and hypervisor cannot read TEE memory',
		ruleAttestationLabel: 'Attestation:',
		ruleAttestationText: 'remote parties can verify which software is sealed inside'
	},
	privacyPromise: {
		srDescription:
			'Comparison of a policy promise versus hardware-backed proof with in-chat verification.',
		title: 'Trust model',
		policyVsHardwareTag: 'policy vs hardware',
		typicalBotLabel: 'Typical cloud bot',
		privacyPolicyLine: 'Privacy policy',
		legalAgreementLine: 'Legal agreement',
		trustVendorHint: 'you trust the vendor',
		sigstackLabel: 'Sigstack',
		teeIsolationLine: 'TEE isolation',
		verifyChallengeLine: '!verify challenge',
		checkBoxHint: 'you can check the box',
		rulePromiseLabel: 'Promise:',
		rulePromiseText: 'written terms the host could still violate in practice',
		ruleProofLabel: 'Proof:',
		ruleProofBefore: 'sealed memory plus ',
		ruleProofAfter: ' for the code Sigstack runs'
	}
};
